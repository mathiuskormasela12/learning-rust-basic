use std::ops::Not;

fn main() {
	println!("Hello, world!");
}

/* 
	A. Struct
	   Struct is a data type like tupple 
		 that can hold multiple values with different
		 data types, but instead of using index to access
		 tha values, Struct uses field names to access the
		 values.

		 By default, Struct is immutable, but we can make
		 it mutable by using the mut keyword.

		 On OOP concept, Struct is called as Class, and instance
		 of Struct is called as Object.

		 Formula :
		 - Create a struct
		 struct StructName {
		  field_name: data_type,
		 }
		 - Create a instance of the struck
		 let instance_name: StructName = StructName {
		  field_name: value,
		 }

		 noted :
		 1. Naming convention of the struck name is PascalCase.
		 2. We can use reference in Struct field, but we should use Lifetime to do that, if not it would make dangling pointer/reference error.
*/
// Define a struct
struct Person {
	first_name: String,
	last_name: String,
	age: u8,
}

#[test]
fn learning_struct() {
	// Create a instance of the struck
	let kotori: Person = Person {
		last_name: String::from("Ayase"),
		age: 20,
		first_name: String::from("Kotori")
	};

	println!("First name: {}", kotori.first_name);
	println!("Last name: {}", kotori.last_name);
	println!("Age: {}", kotori.age);
}

fn print_person(person: &Person) {
	println!("First name: {}", person.first_name);
	println!("Last name: {}", person.last_name);
	println!("Age: {}", person.age);
}

#[test]
fn learning_struct_with_function() {
	let sato_rika: Person = Person {
		first_name: String::from("Rika"),
		last_name: String::from("Sato"),
		age: 24,
	};

	/* 
		Because struct is a data type, 
		we can pass it to the function parameter 
		or function return value.

		Keep in mind, if Struct is unfixed-data type
		that store in heap, so the ownership movement
		takes place, so we need to pass Struct by reference/pointer. 
	*/ 
	print_person(&sato_rika);
	println!("{}", sato_rika.first_name); // this line could be error if we pass the sato_rika by value, not using reference, because Struct will performe ownership movement.
}

#[test]
fn learning_struct_with_shorthand_syntax() {
	let first_name: String = String::from("Kotori");

	let _kotori: Person = Person {
		first_name: first_name.clone(),
		age: 20,
		last_name: String::from("Ayase")
	};

	println!("{}", first_name)
}

#[test]
fn struct_update_syntax() {
	let kotori: Person = Person {
		first_name: String::from("Kotori"),
		last_name: String::from("Ayase"),
		age: 20,
	};

	// Create a new instance but with previous instance's values using Struct Update Syntax
	// For field that has unfixed-data type (like first_name), the ownership movement takes place, so we need to use the clone method to create a new instance.
	// let new_kotori: Person = Person {..kotori}; // without using clone method
	// println!("{}", kotori.first_name); // this one coule be error, because kotori.first_name is a unfixed-data type, so the ownership movement takes place

	let _new_kotori: Person = Person {
		first_name: kotori.first_name.clone(), // clone the first_name field
		..kotori // should be put at the end, if not will be error
	};// with  clone method
	println!("{}", kotori.first_name); // this one will be success, because we use the clone method to create a new instance.
}

/* 
	Tupple Struct
	A Tupple Struct is a struct that 
	doesn't has field names and we use
	index to access the values.

	Formula :
	Define a Tupple Struct
	struct StructName(data_type, data_type, ...);
	Create a instance of the Tupple Struct
	let instance_name: StructName = StructName(value, value, ...)
*/
struct GeoPoint(f64, f64);

#[test]
fn tupple_struct() {
	let tokyo: GeoPoint = GeoPoint(35.20292, 139.29292);
	println!("Latitude: {}", tokyo.0);
	println!("Longitude: {}", tokyo.1)
}

/* 
	Struct without Field.
	A Struct withou field is called as Unit Struct.

	Unit Struct actually is unit data type.

	Currently we don't have any use case for Unit Struct,
	but it will be useful after we learn about Traits.
*/
struct Nothing;
#[test]
fn unit_struct() {
	let _nothing: Nothing = Nothing;
	let _nothing2: Nothing = Nothing{};
}
