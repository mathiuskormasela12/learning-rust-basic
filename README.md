# Unit Test

## What
Unit test is set of codes are used to test if our codes work well or not

## How to write Unit Test
Unit test is written by adding ``#[test]`` attribute or decorator in the top of a function.
```
#[test]
fn unit_test_name() {

}
```

## How to run Unit Test
1. Run Spesific Unit Test
   
	 a. ``--exact`` is a flag to tell Rust to run exact unit test name
	 
	 b. ``--nocapture`` is a flag to tell Rust to show the printed text that is printed by ``println!()`` or ``print!()`` macro in terminal
	```
	cargo test unit_test_name -- --exact --nocapture
	```
2. Run all unit test
	 
	 ```
	 cargo test --  --nocapture
	 ```