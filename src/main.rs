fn main() {
	println!("Hello, 世界!");
}

#[test]
fn learn_variable() {
	/*
		A. Variable
		   Variable is a place for us to store value.
			 Variable is Immutable in Rust by default, so after defining
			 a variable, we can't change its value. But we can
			 make our variable become mutable. It can be done
			 by adding mut keyword after let keyword.

			 Formula :
			 A. Defining Immutable Variable
			 let variable_name = value;

			 B. Defining Mutable Variable
			 let mut variable_name = value;

			 Noted :
			 By default In Rust all variables are immutable.

	*/

	let girl_friend = "Yuina Deguchi"; // create immutable variable (value can't be changed)
	let mut me = "Matthew"; // create immutable variable (value can't be changed)
	println!("{} loves {}", me, girl_friend);

	/* 
		change value of immutable variable, girl_friend.
		But this will make Rust trows error. Because immutable
		variable can't be changed.

		Error name :
		cannot mutate immutable variable `girl_friend`
	*/
	// girl_friend = "Mako Sakashita";

	// Value of mutable variable can be updated
	me = "Matthew Kormasela";
	println!("{} loves {} forever", me, girl_friend);

}

#[test]
fn create_variable_with_same_name() {
	let name = "Rust";
	println!("This is {}", name);

	/*
		Rust allows us to have variable with the same name.
		But when defining variable with the same name,
		the latest variable will be created and store
		in different memory then the previous variable
		value can't be accessed. This one called as
		Shadowing.
	*/
	let name = "Rust lang";
	println!("This is {}", name);
}