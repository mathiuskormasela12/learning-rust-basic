fn main() {
    println!("Hello, world!");
}

/*
A. Loop
   Loop is syntax to do looping in Rust.
   Loop is not like other looping in other programming language
   that the loop will be stopped automatically based on the condition,
   but loop in Rust, we have to stop the loop manually using break keyword.
*/
#[test]
fn learning_loop() {
  let mut counter: i32 = 0;
  
  loop {
    if counter > 10 {
      // to stop the loop
      break;
    }

    if counter % 2 > 0 {
      counter += 1;
      // to skip the rest of the code in the current iteration and go to the next iteration
      continue;
    }

    println!("Counter is: {}", counter);
    counter += 1;
  }
}

#[test] 
fn learning_loop_return() {
  let mut counter: i32 = 0;

  // to return value from the loop
  let result: i32 = loop {
    if counter > 10 {
      break counter;
    }

    counter += 1;
  };

  println!("Result is: {}", result);
}

/*
While Loop

This is a while-loop syntax to do looping in Rust.
We can use break & continue keyword as well in while loop.
*/
#[test] 
fn learning_while_loop() {
  // Initializationi
  let mut counter: i32 = 0;

  // Condition
  while counter < 10 {
    println!("Counter is: {}", counter);
    counter += 1; // incremment or decrement
  }
}