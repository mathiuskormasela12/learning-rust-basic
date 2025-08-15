fn main() {
	println!("Hello, 世界!");
}

#[test]
fn tupple() {
	/* 
		A. Compound Data Type
			 Compound is data type that has multiple 
			 value.

			 a. Tupple
			 	  Tuple is a compound data type in Rust 
					that can hold multiple data types. However, 
					it has a fixed length. This means that once 
					a tuple is defined with a specific number of 
					items, its length cannot be changed, and its 
					data type cannot be modified.

					Formula :
					let variable_name: (data_type...) = (value...);   	
	*/

	// Define Tupple
	let lang: (i32, f64, bool) = (12, 7.4, true);
	println!("{:?}", lang);

	/*
		Tupple by default is 
		immutable so we can't change 
		its value. To be able to change
		its value we have to make it to be
		mutable.
	*/
	let mut lang: (char, i64, bool) = ('A', -100, false);
	// Change tupple value, but we can't add more items. The length is still fixed
	// even we have update the tupple to mutable
	lang.0 = 'B';
	lang.1 = 100;
	lang.2 = true;
	// lang.2 = 10; value in index 2 is boolelan, so we'll get an error if we change its value to number value, like in this example.
	println!("{:?}", lang); // {:?} this one is for showing debug information, because we can't print tupple using normal curly bracket {} only. 

	// Tupple Destructuring
	// When there is item that is unused we can type underscore only
	// let (word, _, _) = lang;
	// println!("Tupple Destructuring = {}", word)
	let (word, num, boolean) = lang;
	println!("Tupple Destructuring = {} {} {}", word, num, boolean);
}

fn unit() {
	println!("Hello Tupple");
}

#[test]
fn unit_tupple() {
	// Unit is an empty tupple
	let empty_tupple: () = ();
	println!("Unit = {:?}", empty_tupple);

	// Unit can be found as a data type for value that's returned by a function/macro that don't return any value
	let value: () = unit();
	println!("Unit From Function = {:?}", value);

	// macro println!() return unit tupple as well
	let ww = println!("Hello");
	println!("{:?}", ww);
}