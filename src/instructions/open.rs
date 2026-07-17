use pinocchio::{
    cpi::{Seed, Signer},
    error::ProgramError,
    sysvars::{rent::Rent, Sysvar},
    AccountView, ProgramResult,
};
use pinocchio_system::instructions::CreateAccount;

pub struct OpenVaultAccounts<'a> {
    pub payer: &'a AccountView,
    pub vault: &'a AccountView,
}
impl<'a> TryFrom<&'a mut [AccountView]> for OpenVaultAccounts<'a> {
    type Error = ProgramError;
    fn try_from(accounts: &'a mut [AccountView]) -> Result<Self, Self::Error> {
        let [payer, vault, _system_program] = accounts else {
            return Err(ProgramError::NotEnoughAccountKeys);
        };
        Ok(OpenVaultAccounts { payer, vault })
    }
}

pub struct OpenVaultInstructionData {
    pub hash: [u8; 32],
    pub bump: [u8; 1],
}
impl TryFrom<&[u8]> for OpenVaultInstructionData {
    type Error = ProgramError;
    fn try_from(data: &[u8]) -> Result<Self, Self::Error> {
        if data.len() != core::mem::size_of::<OpenVaultInstructionData>() {
            return Err(ProgramError::InvalidInstructionData);
        }
        let hash = data[0..32]
            .try_into()
            .map_err(|_| ProgramError::InvalidInstructionData)?;
        let bump = data[32..33]
            .try_into()
            .map_err(|_| ProgramError::InvalidInstructionData)?;
        Ok(Self { hash, bump })
    }
}

pub struct OpenVault<'a> {
    accounts: OpenVaultAccounts<'a>,
    instruction_data: OpenVaultInstructionData,
}
impl<'a> TryFrom<(&'a [u8], &'a mut [AccountView])> for OpenVault<'a> {
    type Error = ProgramError;
    fn try_from((data, accounts): (&'a [u8], &'a mut [AccountView])) -> Result<Self, Self::Error> {
        let accounts = OpenVaultAccounts::try_from(accounts)?;
        let instruction_data = OpenVaultInstructionData::try_from(data)?;
        Ok(Self {
            accounts,
            instruction_data,
        })
    }
}
impl<'a> OpenVault<'a> {
    pub const DISCRIMINATOR: &'a u8 = &0u8;
    pub fn process(&mut self) -> ProgramResult {
        let lamports = Rent::get()?.try_minimum_balance(0)?;
        let seeds = [
            Seed::from(&self.instruction_data.hash),
            Seed::from(&self.instruction_data.bump),
        ];
        CreateAccount {
            from: self.accounts.payer,
            to: self.accounts.vault,
            lamports,
            space: 0,
            owner: &crate::ID,
        }
        .invoke_signed(&[Signer::from(&seeds)])
    }
}
