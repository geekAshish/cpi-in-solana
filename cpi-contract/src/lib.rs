use solana_program::{account_info::{next_account_info, AccountInfo}, instruction::{AccountMeta, Instruction}, program::invoke, entrypoint::{ProgramResult}, entrypoint, program_error::ProgramError, pubkey::Pubkey};

entrypoint!(process_instruction);

fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8]
) -> ProgramResult {
    let mut iter = accounts.iter();
    let data_account = next_account_info(&mut iter)?;
    let double_contract_address = next_account_info(&mut iter)?; // the next contract which we're intaracting with

    let instruction = Instruction {
        program_id: *double_contract_address.key,
        accounts: vec![
            AccountMeta {
                is_signer: true,
                is_writable: true,
                pubkey: *data_account.key
            }
        ],
        data: vec![]
    };

    let res = invoke(&instruction, &[data_account.clone()])?;

    Ok(())
}