fn main() {
  println!("Hello, world!");
}

struct Aidoru {
  first_name: String,
  last_name: String,
  age: u8,
}

// Method is a function that is associated with a struct where we can access the struct's fields
// It looks like method on OOP languages
/* 
Formula :
impl StructName {
  fn method_name(&self) {
  
  }
}

&self is like this keyword in OOP languages. we should use
reference, if not the fields will be moved to the method (Ownership Movement)

noted: 
First argument of the method is always &self, after that we can add the arguments as we want
*/
impl Aidoru {
  // Method
  fn say_hello(&self) -> String {
    format!("こんにちは、{}{}です！ {}歳です！", self.last_name, self.first_name, self.age)
  }

  // Associated Function. It's like static method in OOP languages, we can call throught the Struct Name without creating an instance of the struct
  fn say_hello_en(first_name: &str, last_name: &str, age: u8) -> String {
    format!("こんにちは、{}{}です！ {}歳です！", last_name, first_name, age)
  } 
}

#[test]
fn learning_method() {
  let kotori: Aidoru = Aidoru {
    first_name: String::from("ことり"),
    last_name: String::from("綾瀬"),
    age: 20,
  };

  // Access the method, we should use the dot notation to access the method from the instance of the struct
  let message: String = kotori.say_hello();
  println!("{}", message);
}


#[test]
fn learning_associated_function() {
  // Access the Associated Function, we should use the Struct Name followed by the :: (Double Colon) and the function name
  // StructName::function_name()
  let message: String = Aidoru::say_hello_en("りか", "佐藤", 24);
  println!("{}", message);
}