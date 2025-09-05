fn main() {
	println!("Hello, 世界!");
}

#[test]
fn ownership_management() {
	/*
		A. Ownership Rules
			 1. All values should has an owner
			 2. Single value should be had by a single owner
			 3. After variable leaves from its scope, 
			 		that variable and its value will be removed 
					because it will be inaccessible.
	*/
	//  println!("{}", a); // this variable can't be accessed because in this line, "a" variable has not been created
	let a: i32 = 10; // "a" variable can be accessed start from here

	{
		//  println!("{}", b); // this variable can't be accessed because in this line, "b" variable has not been created 
		let b: i32 = 20;  // "b" variable can be accessed start from here
		println!("{}", b);
	} // start from here, "b" variable has been removed from memory since this variable become inaccessible

	println!("{}", a);
}

#[test]
fn data_copy() {
	/* 
		Data copy happens in fixed-data-type 
		(value that is stored on stack).

		This one happens, In Rust a single value
		can be owned by a single owner only.
	*/
	let x: i32 = 100;
	let y: i32 = x; // in this line, Rust will copy value from "x" variable to "y" variable
	println!("{}", y);
}

#[test]
fn data_clone() {
	/* 
		Data copy don't happen in unfixed-data-type
		(value that is stored on heap). 

		But Ownership Movement will happen instead.
	*/
	let name: String = String::from("Matthew");
	let name2: String = name; // in this line Ownership Movement will take place, after this we can't access name variable anymore because its value has been transfered to name2 variable
	println!("{}", name2);
	// println!("{}", name); // this one will make an error, since name variable can't be accessed since its value has been transfered to name2 variable

	/* 
		In unfixed-data-type Ownership movement
		will happen, but if we want to do a data copy
		it's still possible but in unfixed-data-type 
		it's called as clone.

		In all unfixed data type, Rust gives us clone
		method to this thing.
	*/
	let name3: String = String::from("こんにちは！");
	let name4: String = name3.clone(); // doing data clone
	println!("これは {} {}", name3, name4);
}

#[test]
fn conditional() {
	// If-else
	let value = 20;

	// you can wrap the condition with brackets like (value >= 90) or not, bcz it's optional
	if value >= 90 {
		println!("Very Good!");
	} else if value >= 80 {
		println!("Good!");
	} else {
		println!("Bad!");
	}
}

#[test]
fn let_statement_with_if_else() {
	let value: i32 = 20;

	// To return value with if-else condition, this one will happen because in Rust if-else is an expression.
	let result: &str = if value >= 90 {
		"Very Good!"
	} else if value >= 80 {
		"Good!"
	} else {
		"Bad!"
	};
	println!("{}", result);
}