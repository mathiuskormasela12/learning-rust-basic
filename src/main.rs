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

#[test]
fn range_patterns() {
  let value = 67;

  match  value {
    // You can use Range data type with Pattern Matching as well
    75..=100 => {
      println!("Great!");
    }

    50..=74 => {
      println!("Good!");
    }

    25..=49 => {
      println!("Not Bad!");
    }

    0..=24 => {
      println!("Bad!");
    }

      /* if we don't want to use the other 
      value, we can use the "_" operator 
      instead to ignore the value, 
      like this :
       _ => {
        println!("Invalid value {}", other);
      } 
    */
    other => {
      println!("Invalid value {}", other);
    }
  }
}

struct GeoPoint(f64, f64);

#[test]
fn tupple_struct_patern_matching() {
  let geo: GeoPoint = GeoPoint(0.0, 12.0);

  /* 
    Pattern Matching with Tupple Struct
  */
  match geo {
    GeoPoint(long, 11.0) => { // if the latitude is 11.0 then this block will be executed
      println!("Longitude: {}", long);
    }

    GeoPoint(0.0, lat) => {  // if the longitude is 0.0 then this block will be executed
      println!("Latitude: {}", lat);
    }

    GeoPoint(long, lat) => { // this block is like the else block in the if-statement
      println!("Longitude: {}, Latitude: {}", long, lat);
    }
  }
}

struct Person {
  first_name: String,
  last_name: String,
  age: u8
}

#[test]
fn struct_pattern_matching() {
  let kotori: Person = Person {
    first_name: String::from("ことり"),
    last_name: String::from("綾瀬"),
    age: 20,
  };

  // This one patern matching with Struct to destructure the struct
  match kotori {
    // If this block, because we don't need the age property, we use the ".." operator to ignore the age property
    Person {first_name, last_name, ..} => {
      println!("{}{} が好きです！", last_name, first_name);
    }
  }
}

enum RainTree {
  Kotori(String, bool),
  Rika(String, bool),
  Mio(String, bool),
}

#[test]
fn test_ignoring_properties_with_enum() {
  let mio: RainTree = RainTree::Mio(String::from("みおちゃん"), false);

  match mio {
    // For Enum, we can't use the ".." operator to ignore the properties, we use the "_" operator instead
    RainTree::Kotori(name, _) => {
      println!("{}が好きです！", name);
    }
    
    RainTree::Rika(name, _) => {
      println!("{}が本当に好きです！", name);
    }

    RainTree::Mio(name, _) => {
      println!("{}を守りたいです！", name);
    }
  }
}

#[test]
fn test_ignoring_properties_with_tupple_struct() {
  let tokyo: GeoPoint = GeoPoint(139.767306, 35.681236);

  match tokyo {
     // For Tupple Struct, we can't use the ".." operator to ignore the properties, we use the "_" operator instead
    GeoPoint(long, _) => {
      println!("Tokyo Longitude: {}", long);
    }
  }
}

#[test]
fn match_expression() {
  let onna_no_ko: &str = "Rika";

  // Match is an Expression like If, Loop or While, so we can use it to return a value
  let sukinahito = match onna_no_ko {
    "Kotori" => "好きかもね！",
    "Mio" => {
      "妹どうして見るよ！"
    },
    "Rika" => {
      "絶対好きです!"
    },
    _ => "いないよ！"
  };
  println!("{}", sukinahito);
}