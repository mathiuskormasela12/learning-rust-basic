fn main() {
    println!("Hello, world!");
}

#[test]
fn learning_function_ownership_in_function() {
  let first_name: &str = "Yuuka";
  let last_name: &str = "Suzuki";

  // For fixed-type data-type, when we pass the value to to function as parameter, it will be copied to the function
  print_name(first_name, last_name);
  println!("{} {}", first_name, last_name);

  let first_name: String = String::from("Yuuka");
  let last_name: String = String::from("Suzuki");

  // For unfixed-type data-type, when we pass the value to function as parameter, it will be moved to the function and original variable cannot be accessed
  print_name_2(first_name.clone(), last_name.clone());
  // println!("{} {}", first_name, last_name); // This will not work because first_name and last_name are moved to the function

  let first_name: String = String::from("Yuuka");
  let last_name: String = String::from("Suzuki");

  let (first_name, last_name) = print_name_3(first_name.clone(), last_name.clone());
  println!("{} {}", first_name, last_name); 
}

fn print_name(first_name: &str, last_name: &str) {
  println!("{} {}", first_name, last_name);
}

fn print_name_2(first_name: String, last_name: String) {
  println!("{} {}", first_name, last_name);
}

fn print_name_3(first_name: String, last_name: String) -> (String, String) {
  println!("{} {}", first_name, last_name);
  (first_name, last_name)  // return tupple if we want to return back the ownership for the unfixed-size data-type
}
