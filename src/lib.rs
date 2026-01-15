use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    program_error::ProgramError,
    pubkey::Pubkey,
};

// ✅ Estructura de datos que guardaremos
#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct MyData {
    pub value: u32,
}

// ✅ Punto de entrada del programa
entrypoint!(process_instruction);

fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    msg!("Programa ejecutado");

    let accounts_iter = &mut accounts.iter();
    let account = next_account_info(accounts_iter)?;

    // ✅ Deserializar el dato de la cuenta
    let mut my_data = MyData::try_from_slice(&account.data.borrow())?;

    // ✅ Tomar un u32 desde los primeros 4 bytes del input
    if instruction_data.len() < 4 {
        msg!("input insuficiente");
        return Err(ProgramError::InvalidInstructionData);
    }

    let input_value = u32::from_le_bytes(instruction_data[0..4].try_into().unwrap());
    msg!("Nuevo valor: {}", input_value);

    // ✅ Guardar valor
    my_data.value = input_value;
    my_data.serialize(&mut &mut account.data.borrow_mut()[..])?;

    msg!("Valor actualizado correctamente");
    Ok(())
}
