use anchor_lang::prelude::*;

// This is your program's public key and it will update
// automatically when you build the project.
declare_id!("CJX1WK6DXYVeWXDGtLs9CtPHgbE2ToGr1tinUWWHJh6z");

// impl pdas

#[program]
mod hello_anchor {
    use super::*;
    pub fn initialize(ctx: Context<InitializeFavourites>) -> Result<()> {

        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeFavourites<'info>{

#[account(
    init ,
    seeds=[b"favourites",signer.key().as_ref()],
    bump,
    payer = signer,
    space = 8 +  1  + 10  + (10 * 20  + 4)
)]
pub user_account : Account<'info , Favourites>,

#[account(mut)]
pub signer:Signer<'info>,


pub system_program : Program<'info,System>,
}


#[account]
pub struct Favourites {
    
    pub fav_num : u8,
    // #[max_len(10)]
    pub fav_color : String,
    //  #[max_len(10,20)]
    pub fav_hobbies : Vec<String>,
}

// error handling ....
#[error_code]
pub enum CUSTOMERROR {
    #[msg("Fav number can only be of 10 digits")]
    NumOverflow,
    ColorOverflow,
    HobbyOverflow,
}


















// #[derive(Accounts)]
// pub struct Initialize<'info> {
//     // We must specify the space in order to initialize an account.
//     // First 8 bytes are default account discriminator,
//     // next 8 bytes come from NewAccount.data being type u64.
//     // (u64 = 64 bits unsigned integer = 8 bytes)
//     #[account(init, payer = signer, space = 8 + 8)]
//     pub new_account: Account<'info, NewAccount>,
//     #[account(mut)]
//     pub signer: Signer<'info>,
//     pub system_program: Program<'info, System>,
// }

// #[account]
// pub struct NewAccount {
//     data: u64
// }
