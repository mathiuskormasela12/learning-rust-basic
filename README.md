# Rust Basic

## History
1. Rust is a programming language was created by Graydon Hoare from Mozilla Research as personal project in 2006.
2. Mozilla started to support this project in 2009 as experiment for their browser engine called Servo and announced it in 2010 officially.
3. Rust was released publicly in 2015

## Benefits
1. Memory Safety, one of main feature of Rust is safety memory processing
2. High Performance, Rust was designed to have very high performance. In some cases, Rust can reach almost as fast as C/C++
3. Safety Concurrency, Rust has safety concurrency by default.
4. Better Code Maintenance, Rust support clean and safety coding practice, that means Developer is forced to write good codes always.

## Rust Compiler
When we want to run Rust codes, we have to build our codes into binary file using ``cargo build`` command and then we can run the binary or executable file.

## Rust Minimal Project
1. src folder, this folder is filled by our Rust codes. We'll put our codes in this folder
2. src/main.rs, in the src folder we have main.rs file. This one is Rust main file and we can't rename the filename, because when we run ``cargo run`` or ``cargo build``, Rust will call this file automatically.
3. Cargo.lock, this one is filled by Rust configuration (don't touch or edit this file)
4. Cargo.toml, this one is filled by our project configuration. We can see our project name, version and edition
5. target, this folder is willed by our compiled codes (binary file). This file will be ignored when we push our code to Github.
6. .gitignore, this is Git special file to tell Git, which file that will be ignored when we push our code to Github. 

## Rust Basic Command
1. Create a new project

	```
	cargo new project-name
	```
2. Check if Rust has been installed properly

	```
	rustup check
	```
3. Check Rust Version

	```
	rustc --version
	```
4. Update Rust

	```
	rustup update
	```
5. Running code

	```
	cargo run
	```

6. Build Rust to binary file
	 - Debug
		```
		cargo build
		```
	 - Release (for production)
		```
		cargo build --release
		```

## Rust Unit Test
In Rust, we can't run a specific file, because ``cargo run`` will always call `main.rs` file. If we want to run spesific code only we can use unit test instead.

## Cargo
Cargo is Rust Package Management. Cargo can be used to compile our code, dependency management, testing, etc. When we have installed Rust, we have had Cargo as well, so we don't need to install it manually. To check cargo version we can run ```cargo --version```
