fn main() {
	println!("Boolean & Char");
}

#[test]
fn data_type_boolean() {
	/* 
		A. Boolean
			 Boolean is a data type that 
			 only has 2 values, true or false.

			 Formula :
			 lat variable_name: bool = value;
	*/
	let dokushin: bool = false;
	let sukinahitogaaruka: bool = true;
	println!("独身 = {}", dokushin);
	println!("好きな人があるか？ = {}", sukinahitogaaruka);
}

#[test]
fn comparison_operator() {
	let x = 2;
	// This will produce boolean value
	println!("X is more than 3, {}", x > 3);
	println!("X is less then 3, {}", x < 3);
	println!("X is more and equal with 5, {}", x >= 5);
	println!("X is less and equel with 2, {}", x <= 2);
	println!("X is equal with 2, {}", x == 2);
	println!("X is not equal with 10, {}", x != 10);
}

#[test]
fn boolean_operation() {
	let x = 20;
	let y = 10;
	// And, all items should be true if you want to produce true
	println!("{}", x == 20 && y == 10); // true 
	println!("{}", x == 20 && y == 100); // false
	// Or, if one of item is true, the result will be true
	println!("{}", x == 20 || y == 100); // true
	// Negation, true will be false and false will be true
	let n: bool = true;
	println!("Negation {}", !n); // will be false
}

#[test]
fn char_type () {
	/* 
		Char
		Char is data type for single charater
		and you have to use single quote instead
		of double quotes. Because double quotes
		for string type. 

		You only can store one character, 
		if you fill it with more than one 
		charater like A+ for example. 
		Rust will thrown an error.
	*/
	let grade: char = 'A';
	println!("Grade = {}", grade);
}