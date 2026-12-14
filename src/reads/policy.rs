use crate::ddcci::address::Address;
use crate::ddcci::capabilities::Capabilities;
use crate::profiles::access::{Access, ReadWhen};
use crate::profiles::catalog::Catalog;
use crate::profiles::matching::ReadAdvertisement;
use crate::profiles::profile::{MonitorModel, Profile};
use crate::profiles::register::Register;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadOptions {
    pub probe: bool,
    pub vendor: bool,
}

pub struct ReadPolicy {
    pub profile: Profile,
    restrictions: BTreeMap<Address, String>,
    advertised: BTreeSet<Address>,
    read_advertisement: Vec<ReadAdvertisement>,
}

#[derive(Debug)]
pub struct ReadDecision<'a> {
    pub(crate) address: Address,
    pub(crate) register: Option<&'a Register>,
    pub prerequisite: Option<&'a ReadWhen>,
    pub(crate) allow_zero_item: bool,
    pub(crate) context: Option<(Address, bool)>,
}

impl<'a> ReadDecision<'a> {
    pub fn register(&self) -> Option<&'a Register> {
        self.register
    }
}

impl ReadPolicy {
    pub fn resolve(
        catalog: &Catalog,
        identity: &MonitorModel,
        model: Option<&str>,
    ) -> Result<Self, String> {
        Self::resolve_with_capabilities(catalog, identity, model, None)
    }

    pub fn resolve_with_capabilities(
        catalog: &Catalog,
        identity: &MonitorModel,
        model: Option<&str>,
        capabilities: Option<&Capabilities>,
    ) -> Result<Self, String> {
        let profile = catalog.resolve_with_capabilities(identity, model, capabilities)?;
        let mut restrictions = BTreeMap::new();
        let mut read_advertisement = profile.read_advertisement.clone();
        for register in &profile.registers {
            if let Some(reason) = hard_block(register) {
                restrictions.insert(register.address, reason.into());
            }
        }
        for variant in catalog.unknown_firmware_profiles(identity, model, capabilities)? {
            read_advertisement.extend_from_slice(&variant.read_advertisement);
            for register in &variant.registers {
                let reason = hard_block(register).or_else(|| {
                    register.access.as_ref()?.read_when.as_ref()?;
                    Some("has a read prerequisite")
                });
                if let Some(reason) = reason {
                    restrictions.entry(register.address).or_insert_with(|| {
                        format!(
                            "firmware unknown; FW {}: {reason}",
                            variant.monitor.firmware
                        )
                    });
                }
            }
        }
        Ok(Self {
            profile,
            restrictions,
            advertised: capabilities
                .map(|caps| caps.advertised_addresses().collect())
                .unwrap_or_default(),
            read_advertisement,
        })
    }

    pub fn supports_extended(&self) -> bool {
        self.profile
            .registers
            .iter()
            .any(|register| matches!(register.address, Address::Extended(_)))
    }

    pub fn check(&self, address: Address, probe: bool) -> Result<Option<&Register>, String> {
        if let Some(reason) = self.restrictions.get(&address) {
            return Err(reason.clone());
        }
        if self
            .read_advertisement
            .iter()
            .any(|rule| rule.requires(address))
            && !self.advertised.contains(&address)
        {
            return Err("not advertised in monitor capabilities".into());
        }
        let register = self.profile.register(address);
        if matches!(address, Address::Extended(_)) && register.is_none() {
            return Err("extended register is not defined in the selected catalog".into());
        }
        if let Some(model) = &self.profile.model_support
            && !model.settings.enabled_registers.contains(&address)
        {
            if probe {
                return Ok(None);
            }
            return Err(format!("not enabled in the {} model profile", model.brand));
        }
        if !probe
            && !register
                .and_then(|register| register.access.as_ref())
                .is_some_and(Access::supports_get_vcp)
        {
            return Err("direct scalar read unverified; use --probe to inspect raw replies".into());
        }
        Ok(register)
    }

    pub fn prerequisite(&self, address: Address) -> Result<Option<&ReadWhen>, String> {
        let condition = self
            .profile
            .register(address)
            .and_then(|register| register.access.as_ref())
            .and_then(|access| access.read_when.as_ref());
        if let Some(condition) = condition {
            let prerequisite = self.check(condition.register, false)?;
            if !matches!(condition.register, Address::Vcp(_))
                || prerequisite
                    .and_then(|register| register.access.as_ref())
                    .is_some_and(|access| access.read_when.is_some())
            {
                return Err("invalid or nested read prerequisite".into());
            }
        }
        Ok(condition)
    }

    pub fn decide(&self, address: Address, probe: bool) -> Result<ReadDecision<'_>, String> {
        self.plan_read(address, probe, false, false)
    }

    fn plan_read(
        &self,
        address: Address,
        probe: bool,
        preview: bool,
        scan: bool,
    ) -> Result<ReadDecision<'_>, String> {
        let advertised_scalar =
            scan && matches!(address, Address::Vcp(_)) && self.advertised.contains(&address);
        let register = self.check(address, probe || advertised_scalar)?;
        if matches!(address, Address::Extended(_))
            && !preview
            && !self.advertised.contains(&address)
        {
            return Err("extended item requires live advertisement in capabilities".into());
        }
        let context = register
            .filter(|definition| {
                definition
                    .access
                    .as_ref()
                    .is_some_and(Access::supports_get_vcp)
            })
            .and_then(|definition| definition.format.context_register())
            .and_then(|address| {
                let context = self.check(address, false).ok()?;
                if self.prerequisite(address).ok()?.is_some() {
                    return None;
                }
                let cacheable =
                    context.is_some_and(|register| register.format.context_register().is_none());
                Some((address, cacheable))
            });
        Ok(ReadDecision {
            address,
            register,
            prerequisite: self.prerequisite(address)?,
            allow_zero_item: register.is_some_and(|register| register.allow_zero_item),
            context,
        })
    }

    pub fn firmware_read(&self) -> Result<(), String> {
        let address = Address::Vcp(0xC9);
        self.check(address, false)?;
        if self.prerequisite(address)?.is_some() {
            return Err("firmware lookup would require a prerequisite".into());
        }
        Ok(())
    }

    pub fn scan(
        &self,
        options: ReadOptions,
    ) -> BTreeMap<Address, Result<ReadDecision<'_>, String>> {
        self.scan_plan(options, false)
    }

    pub fn preview_scan(
        &self,
        options: ReadOptions,
    ) -> BTreeMap<Address, Result<Option<&ReadWhen>, String>> {
        self.scan_plan(options, true)
            .into_iter()
            .map(|(address, decision)| (address, decision.map(|read| read.prerequisite)))
            .collect()
    }

    fn scan_plan(
        &self,
        options: ReadOptions,
        preview: bool,
    ) -> BTreeMap<Address, Result<ReadDecision<'_>, String>> {
        let in_scope = |code| !options.vendor || code >= 0xE0;
        let include_extended = preview || !self.advertised.is_empty();
        let mut addresses = BTreeSet::new();
        if options.probe {
            addresses.extend(
                (u8::MIN..=u8::MAX)
                    .filter(|code| in_scope(*code))
                    .map(Address::Vcp),
            );
        }
        addresses.extend(
            self.profile
                .registers
                .iter()
                .map(|register| register.address)
                .filter(|address| match *address {
                    Address::Vcp(code) => in_scope(code),
                    Address::Extended(_) => include_extended,
                }),
        );
        addresses.extend(
            self.advertised
                .iter()
                .copied()
                .filter(|address| match *address {
                    Address::Vcp(code) => in_scope(code),
                    Address::Extended(_) => include_extended,
                }),
        );
        addresses
            .into_iter()
            .map(|address| {
                (
                    address,
                    self.plan_read(address, options.probe, preview, true),
                )
            })
            .collect()
    }
}

fn hard_block(register: &Register) -> Option<&'static str> {
    register.access.as_ref()?.direct_read_block()
}
