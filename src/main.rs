fn main() {
  println!("Hello, world!");
}

/* 
A. Definition
   Enum or Enumeration is data type
   that has some of possible values.

   In Bahasa :
   Enum/Enumeration adalah tipe data
   yang memiliki beberapa kemungkinan value.

   Formula :
   enum EnumName {
    Option1,
    Option2,
    Option3,
    ...
   }

   How to Instantiate an Enum :
   let variable_name: EnumName = EnumName::Option1;
*/
// Create an Enum
enum Level {
  Regular,
  Premium,
  Platinum,
}

#[test]
fn learning_enum() {
  // Instantiate an Enum
  let _regular: Level = Level::Regular;

  // Instantiate an Enum
  let _premium: Level = Level::Premium;

  // Instantiate an Enum
  let _platinum: Level = Level::Platinum;
}

/* 
 Enum Data
 Enum Data is Enum that has data inside
 it.

 Formula :
 enum EnumDataName {
  Option1(DataType1, DataType2),
  Option2(DataType1, DataType2, DataType3),
 }

 How to Instantiate an Enum Data :
 let variable_name: EnumDataName = EnumDataName::Option1(value1, value2);

 Noted :
 We can pass more thab 3 data on Enum Data.
*/
enum Payment {
  // Card Number
  CreditCard(String),

  // Bank Name, Account Number
  BankTransfer(String, String),

  // Ewallet Name, Ewallet Number
  Ewallet(String, String),
}

// We can add a method to the Enum to
impl Payment {
  fn pay(&self, amount: i32) {
    println!("Paying amount : {}", amount);
  }
}

/*
Note :
By default, we can't access the data from an Enum
and even we can't use if-statements to check the enum.
But we can do it using Patern Matching. 
We'll learn about it in the next lesson.
*/

#[test]
fn learning_enum_data() {
  let bca: Payment = Payment::CreditCard(String::from("123456778"));
  bca.pay(100); // we can call the method using dot notation after we instantiate the Enum

  let mandiri: Payment = Payment::BankTransfer(String::from("Mandiri"), String::from("12345678"));
  mandiri.pay(200); // we can call the method using dot notation after we instantiate the Enum

  let gopay: Payment = Payment::Ewallet(String::from("Gopay"), String::from("12345678"));
  gopay.pay(300); // we can call the method using dot notation after we instantiate the Enum
}