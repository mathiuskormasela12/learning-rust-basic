fn main() {
  println!("Hello, world!");
}

/* 
  A. Function
     Function is a block of code that can be called.

     noted:
     Rust allows us to has recursive function as well
*/
// Normal Function
fn say_hello() {
  println!("Hello Rust!");
}

#[test]
fn test_say_hello() {
  say_hello();
}

// Function with Parameters/Arguments
fn say_hello_with_params(name: &str) {
  println!("Hello {}!", name);
}

#[test]
fn test_say_hello_with_params() {
  say_hello_with_params("Matthew");
}

// Function with Return value
fn multiply(x: i32, y: i32) -> i32 {
  /* 
   When we want to return a value we can 
   use keyword return, or if we put that value 
   in the very end of the function we don't 
   need to use return keyword.
  */ 

  // If we want to return value before the end of the function we need to use return keyword
  // return x * y;

  x * y // when the value is in the very end of function no need to use return keyword (in this case we cannot use semi colon as well)
}

#[test]
fn test_multiply() {
  println!("{}", multiply(5, 2));
}

// Recursive Function, function that calls itself
fn factorial(i: i32) -> i32 {
  if i < 1 {
    return 1;
  }

  i * factorial(i - 1)
}

#[test]
fn test_recursive_function() {
  let factorial_num: i32 = 5;
  println!("Factorial of {} is {}", factorial_num, factorial(factorial_num));
}