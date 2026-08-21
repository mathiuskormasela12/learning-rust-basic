fn main() {
  println!("Hello, world!");
}

enum Level {
  Premium,
  Platinum,
  Gold
}

/* 
  A. Pattern Matching

    We can't use if-statements with enum, because
    of that we have to use Pattern Matching instead.
    So we can say, Pattern Matching is a way
    to do if-statement with enum and another data type
    that cannot use if-statement.

    Noted :
    When use Pattern Matching with Enum, we have to
    define all the possible values of the enum, if not
    we will get a compiler error.
*/
#[test]
fn enum_matching() {
  let current_level: Level = Level::Platinum;

  /* 
    A. Pattern Matching with Enum

    Formula :
    match variable_name {
      enum_value_1 => {
        Code block
      }

      enum_value_2 => {
        Code block
      }
    }
  */
  // Pattern Matching with Enum
  match current_level {
    Level::Premium => {
      println!("Current level is Premium");
    }

    Level::Platinum => {
      println!("Current level is Platinum");
    }

    Level::Gold => {
      println!("Current level is Gold");
    }
  }
}

enum Payment {
  CreditCard(String, String, i32),
  Ewallet(String, String, i32),
  DebitCard(String, String, i32),
}

#[test]
fn enum_data_matching() {
  let payment: Payment = Payment::CreditCard(String::from("BCA"), String::from("8282292"), 30000);

  /* 
    B. Pattern Matching with Enum Data

    Formula :
    match variable_name {
      enum_value_1(data_1, data_2) => {
        Code block
      }

      enum_value_2(data_1, data_2) => {
        Code block
      }
    }
  */
  match payment {
    Payment::CreditCard(bank, number, amount) => {
      println!("Payment using {} with number {} for amount {}", bank, number, amount);
    }

    Payment::Ewallet(ewallet, number, amount) => {
      println!("Payment using {} with number {} for amount {}", ewallet, number, amount);
    }

    Payment::DebitCard(bank, number, amount) => {
      println!("Payment using {} with number {} for amount {}", bank, number, amount);
    }
  }
}

#[test]
fn value_matching() {
  let name: &str = "Mikana";

  /* 
    Pattern Matching with Value

    We can use Pattern Matching with Value
    like String, number etc. But We rarely
    use it, because we can use if-statement
    instead.

    Formula :
    match variable_name {
      value_1 => {
        Code block
      }

      value_2 => {
        Code block
      }
    }
  */
  match name {
    "Kotori" => {
      println!("好きです！");
    }

    "Rika" => {
      println!("大好きです！");
    }

    // We can use the pipe operator to match multiple values
    "Mikana" | "Abe" => {
      println!("ありがとうございます！");
    }

    other => {
      println!("{}", other);
    }
  }
}