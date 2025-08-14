fn main() {
	println!("Hello 世界!");
}

#[test]
fn learn_comment() {
	// This one singe line comment
	/* 
		This one multi-line comment
	*/
	println!("Learning Comment in Rust");
}

#[test]
fn data_type() {
	/*
	A. Data Type
	   Rust has two types of data types. First on is
		 Scalar and the second one is Compound. Rust is
		 static-type language that means when we've defined
		 a variable for example we defined integer variable
		 then we can't reassign that variable with boolan value.

		 In Rust we don't need to declare the data type actually.
		 Because Rust is able to assign the data type based on
		 variable value.

		 a. Scalar
		    Scalar is data type that only has one value
				like integer, float, boolean, char, etc.
		 b. Compound
		    Compound is data type that has multiple values
				like tuple and array.

		 
		 Formula :
		 let variable_name: dataType = value;
	*/
	let age: i32 = 24;
	println!("私は{}歳です。", age);
}

#[test]
fn learning_number() {
	/*
		A. Number
			 Rust has some numbers data types.
			 a. Integer
			    Integer is for non-decimal number.
			    Rust separates data type for negative 
					and positive numbers. When we don't define
					the data type for integer variable, Rust will
					set the data type with i32.

					Noted:
					Default data-type is i32

					a. Signed Number :
						 This one data type for Positive & 
						 Negative number.
						 - i8 (the length is 8 bit)
						 - i16 (the length is 16 bit)
						 - i32 (the length is 32 bit)
						 - i62 (the length is 64 bit)
						 - i128 (the length is 128 bit)
					b. Unsigned Number :
						 This one data type for Positive 
						 Only Number.
						 - u8 (the length is 8 bit)
						 - u16 (the length is 16 bit)
						 - u32 (the length is 32 bit)
						 - u64 (the length is 64 bit)
						 - u128 (the length is 128 bit)
			 b. Float
			    Float is data type for decimal number.
					Rust will set the data type with f62
					when we don't define thata data type 
					for decimal number.	

					Noted :
					Default data-typr is f64

					Rust has 2 types of float data type
					- f32 (the length is 32 bit)
					- f64 (the length is 64 bit)
			 c. Usize
			    Usize a data type for integer number, 
					but length based on operating system
					platform, either 32 bit or 64 bit.
					
					a. Signed Number
					   This one data type for positive &
						 negative number.
						 - isize (32 bit/64 bit)
					b. Unsigned Number
					   This one data type for positive 
						 number only.
						 - usize (32 bit/64 bit)

	*/

	// Data type for positive & negative number
	let x: i16 = -20;
	let y: i32 = 25;
	let z: i64 = -30;
	let v: i128 = 35;
	println!("A. Positive & Negative Number");
	println!("x = {}", x);
	println!("y = {}", y);
	println!("z = {}", z);
	println!("v = {}", v);
	println!("");

	// Data type for positive number only
	let x: u16 = 20;
	let y: u32 = 25;
	let z: u64 = 30;
	let v: u128 = 35;
	println!("B. Positive Number Only");
	println!("x = {}", x);
	println!("y = {}", y);
	println!("z = {}", z);
	println!("v = {}", v);
}

#[test]
fn data_type_conversion() {
	/* 
		Data Type Conversion
		In Rust we can convert our number data type
		to another number data type. But we have to
		be carefull to not convert our variable to
		shorter data type in size, because our variable
		value will be 0 (zero). This one called as
		integer overflow.
	*/
	// Convert i8 to f64
	let x: i8 = 120;
	let x: f64 = x as f64;
	println!("Converts i8 data type to f64 type. {}", x);

	/* 
		Please be carefull when converting integer, 
		to prevent Integer Overflow Issue.

		Codes below will lead to Integer Overflow issue.
		Because i8 isn't able to store big integer like
		1000000000000000000. But it's okay if we convert 
		to i128 type, because i128 type is able to store
		big integer
	*/
	let w: i64 = 1000000000000000000;
	let w2: i8 = w as i8;
	println!("Integer Overflow Issue, w2 variable will be 0.");
	println!("w2 = {}", w2);

	// This one it's okay not produce the Integer Overflow issue
	let w: i64 = 1000000000000000000;
	let z: i128 = w as i128;
	println!("It's normal z will be 1000000000000000000");
	println!("z = {}", z);
}

#[test]
fn numeric_operation() {
	let x = 20;
	let y = 10;

	// Operator 
	let times = x * y;
	let divide = x / y;
	let plus = x + y;
	let minus = x - y;
	let modulo = x % y;

	println!("{} times {} = {}", x, y, times);
	println!("{} divide {} = {}", x, y, divide);
	println!("{} plus {} = {}", x, y, plus);
	println!("{} minus {} = {}", x, y, minus);
	println!("{} mod {} = {}", x, y, modulo);

	// Augmented Assignment
	// Only for mutable variable
	let mut x = 2;

	x += 2; // For + operator
	x -= 3; // for - operator
	x *= 4; // for * operator
	x /= 1; // for / operator
	x %= 2; // for % operator
	println!("Result is {}", x);

}