use core::mem::MaybeUninit;

use pinocchio::{error::ProgramError, AccountView, ProgramResult};
use solana_winternitz::signature::WinternitzSignature;

pub struct CloseVaultAccounts<'a> {
    pub vault: &'a mut AccountView,
    pub refund: &'a mut AccountView,
}
impl<'a> TryFrom<&'a mut [AccountView]> for CloseVaultAccounts<'a> {
    type Error = ProgramError;
    fn try_from(accounts: &'a mut [AccountView]) -> Result<Self, Self::Error> {
        let [vault, refund] = accounts else {
            return Err(ProgramError::NotEnoughAccountKeys);
        };
        Ok(Self { vault, refund })
    }
}

pub struct CloseVaultInstructionData {
    pub signature: WinternitzSignature,
    pub bump: [u8; 1],
}
impl TryFrom<&[u8]> for CloseVaultInstructionData {
    type Error = ProgramError;
    fn try_from(data: &[u8]) -> Result<Self, Self::Error> {
        if data.len() != core::mem::size_of::<CloseVaultInstructionData>() {
            return Err(ProgramError::InvalidInstructionData);
        }
        let mut signature_array = MaybeUninit::<[u8; 896]>::uninit();
        unsafe {
            core::ptr::copy_nonoverlapping(
                data[0..896].as_ptr(),
                signature_array.as_mut_ptr() as *mut u8,
                896,
            );
        }
        let signature = WinternitzSignature::from(unsafe { signature_array.assume_init() });
        let bump = data[896..897]
            .try_into()
            .map_err(|_| ProgramError::InvalidInstructionData)?;
        Ok(Self { signature, bump })
    }
}

pub struct CloseVault<'a> {
    accounts: CloseVaultAccounts<'a>,
    instruction_data: CloseVaultInstructionData,
}
impl<'a> TryFrom<(&'a [u8], &'a mut [AccountView])> for CloseVault<'a> {
    type Error = ProgramError;
    fn try_from((data, accounts): (&'a [u8], &'a mut [AccountView])) -> Result<Self, Self::Error> {
        Ok(Self {
            accounts: CloseVaultAccounts::try_from(accounts)?,
            instruction_data: CloseVaultInstructionData::try_from(data)?,
        })
    }
}
impl<'a> CloseVault<'a> {
    pub const DISCRIMINATOR: &'a u8 = &2u8;
    pub fn process(&mut self) -> ProgramResult {
        let hash = self
            .instruction_data
            .signature
            .recover_pubkey(self.accounts.refund.address().as_ref())
            .merklize();
        if solana_nostd_sha256::hashv(&[
            hash.as_ref(),
            self.instruction_data.bump.as_ref(),
            crate::ID.as_ref(),
            b"ProgramDerivedAddress",
        ])
        .ne(self.accounts.vault.address().as_ref())
        {
            return Err(ProgramError::MissingRequiredSignature);
        }
        if self.accounts.vault.address().is_on_curve() {
            return Err(ProgramError::InvalidSeeds);
        }
        self.accounts.refund.set_lamports(
            self.accounts
                .refund
                .lamports()
                .checked_add(self.accounts.vault.lamports())
                .ok_or(ProgramError::ArithmeticOverflow)?,
        );
        self.accounts.vault.close()
    }
}
