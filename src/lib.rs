#![no_std]

mod instructions;

use pinocchio::{entrypoint, error::ProgramError, AccountView, Address, ProgramResult};

use crate::instructions::{CloseVault, OpenVault, SplitVault};

entrypoint!(process_instructions);

pub const ID: Address = Address::from_str_const("22222222222222222222222222222222222222222222");

fn process_instructions(
    _program_id: &Address,
    accounts: &mut [AccountView],
    data: &[u8],
) -> ProgramResult {
    match data.split_first() {
        Some((OpenVault::DISCRIMINATOR, data)) => OpenVault::try_from((data, accounts))?.process(),
        Some((SplitVault::DISCRIMINATOR, data)) => {
            SplitVault::try_from((data, accounts))?.process()
        }
        Some((CloseVault::DISCRIMINATOR, data)) => {
            CloseVault::try_from((data, accounts))?.process()
        }
        _ => Err(ProgramError::InvalidInstructionData),
    }
}
