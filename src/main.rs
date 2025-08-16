fn main() {
	println!("Hello, 世界!");
}

#[test]
fn array() {
	/*
		A. Array 
			 Array is compound data type in Rust,
			 that means Array is able to has multiple values
			 but the data type and length is fixed. 

			 Different Between Array & Tupple :
			 Array :
			 - Multi values
			 - fixed data type
			 - fixed length
			 - has len function to get array length

			 Tupple :
			 - Multi values
			 - able to has more than one data type
			 - fixed length
			 - don't have len function

			 Formula :
			 let variable_name: [data_type1; length1] = [...value]

			 Noted :
			 By default Array is immutable variable and length is fixed.
	*/
	// Immutable Array (default)
	let points: [i32; 4] = [2, 10, 100, 25];
	println!("{:?}", points);

	// Mutable Array
	let mut points: [f64; 2] = [3600.20, 7.8];
	points[0] = 25.1;
	points[1] = 5.5;
	println!("{:?}", points);

	// To get array length
	let length: usize = points.len(); // len function will return usize data type
	println!("Array length {}", length);
}

#[test]
fn nested_array() {
	// Rust Array supports two dimensional array or nested arrat too
	// Formula: let variable_name: [[data_type; length]; length] = [...values]
	let x: [[i64; 3]; 2] = [[2, 10, 5], [100, 50, 2]];
	println!("{:?}", x);

	let _w: (i32, i64) = (10, 100);
	// println!("Tupple does not support len function {:?}", w.len()); // throw errro
}

#[test]
fn constant() {
	/*
		B. Constant
			 Constant is a constant or immutable variable, 
			 you can't change its value once you've assigned
			 it.

			 Rules :
			 - The variable name should be upper-case
			 - You should write the data type explicitly
			 - You should use const keyword instead of let keyword
			 - You should assign its value once variable created. (no re-assign)
			 - You can't use computated value

			 Formula :
			 const variable_name: data_type = value;
	*/
	const IS_RUST_FASTER_THAN_GOLANG: bool = true;
	println!("{}", IS_RUST_FASTER_THAN_GOLANG);
}

#[test]
fn variable_scope() {
	/*
		C. Variable Scope
			 In the programming language Rust, 
			 variable scope refers to the accessibility 
			 of a variable within a specific code block. 
			 It determines whether a variable is visible 
			 or not within the code. 
	*/
	/* 
		Since x variable is defined in variable_scope 
		function, that means this variable can be 
		accessed in the variable_scope function and
		its inner scope. But this variable can't be accessed
		in outer scope, for example in other function or in global
		scope. If you define the variable in global scope, it's meants
		the variable can be accessed in all function and scope in you
		codes.
	*/
	// scope of variable_scope
	let x: i32 = 20;

	// inner scope of variable_scope
	/* 
		All variables are defined on 
		this scope only available in this scope 
		and not avaialble on its parent scope, 
		global scope or other function scope
	*/
	{
		println!("{}", x); // variable x can be accessed in this scope since this variable is defined on its parent scope
		let y: i32 = 100; // defining variable on this scope
		println!("{}", y);
	}

	// this code will produce an error, becayase y variable isn't avaible in this scope, since it's defined on inner scope 
	// println!("{}", y);
}