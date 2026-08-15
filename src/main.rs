fn main() {
	println!("Hello, world!");
}

#[test]
fn string_slice() {
	/* 
		in Rust we have a string slice data type like we have studied before.
		But string slice actually is a slice/reference to a string, so it doesn't
		own the data, it just borrows the data from the string.
		Because of that, the string slice is a fixed-size data type and will
		be store in the stack and the data is immutable. Even if we add the mut
		keyword to the string slice, the thata will not be updated, but Rust
		will create a new value and assign it to the variable while the old value
		is still in the memory.

		Because string slice is a slice, so we can use the slice syntax
		that we have studied before to get some part of our existing string.

		keep in mind the range syntax :
		[start..end]
	*/
	let name: String = String::from("Ayase Kotori"); // we create a string variable

	let first_name: &str = &name[0..5]; // we use the string slice to get some of parts of the string variable
	println!("First name: {}", first_name);

	let last_name: &str = &name[6..]; // we use the string slice to get some of parts of the string variable
	println!("Last name: {}", last_name);
}