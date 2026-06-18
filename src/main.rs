
//Borrowing
// fn main(){
//     let s1: String = String::from("World");
//     let s2 = &s1;

//     println!("Hello, {}",s1);
// }

#[allow(dead_code)]
struct Account{
    credit: (),
    debit: (),
    // tax: (),
}

use std::io;
fn main(){
    // #[warn(unused_variables)]
    let _anjola_bank = Account{
        credit: println!("Your Gross Income is 80000, Anjola"),

        debit: {
            println!("__________________________________");
            println!("How much do you want to deduct?:");
            
            let mut main_debit = String::new();

            io::stdin().read_line(&mut main_debit).expect("Cannot Read line");

            let main_debit: i32 = main_debit.trim().parse().expect("Did it work?");
            
            println!("________________________________");
            println!("Your Debit is: {}",main_debit);
            println!("____________________________");


            let taxable_income = 80000 - main_debit;
            println!("Your taxable income is: {}", taxable_income);
            println!("_________________________________");


            // let tax_rate = 0.1;
            let tax: i32 = taxable_income / 10;
            println!("Your tax is: {} ", tax);

        },
    };
}