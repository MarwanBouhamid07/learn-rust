

                            //variables and its type 


fn variables() {
    let mut x= 4;//we use mut for use the variable many times withoute definite
    println!( "x is : {}", x);//print on console

    let mut z = 32 as f32;//change the type 
    
    print!("{}",z);
    

                  // type integer (positive , negative)
    //:i8 => type number => use 8bits => use it for very small numbers
    //:i16 => type number => use 16bits => use it for small numbers
    //:i32 => type number => use 32bits => use it for meduim numbers
    //:i64 => type number => use 64bits => use it for large numbers
    //:i128 => type number => use 128bits => use it for very large numbers
              
              
              //whene you need to know always is positive 
    //:unsigned

                   // type integer (positive)
    
    //:u8 => type number => use 8bits => use it for very small numbers
    //:u16 => type number => use 8bits => use it for very small numbersd
    //:u32 => type number
    //:u64 => type number
    //:u128 => type number

                    //float number
    //:f32....
                    //when you want to know a negative numbers nad positive
    //:signed
    
                
    //:&str => type string and must use a double quotes you well use it whene you need to type sentence or word not just a letter
    //:char => type string and must use a single quotes you well use it when you need to type one letter

                    //booleeen
    //:false
    //:true


    
    {
        let x = x - 3;
        println!("x is : {}", x)
    }

    let x ="x +1";
    println!("x is : {}", x);

    const SAY_HELLO:&str = "hello";// when we use const you must type the vaiable capitalize and its type 
    println!("{}", SAY_HELLO);



                    //Tuple 
    let _new_tuple:(i8,char,bool) = (1,'a',false);

    println!("{}",_new_tuple.2);

                    //Array
    let _newArray : [&str ; 2] = ["a","120"];
    println!("{}",_newArray[0]);
}

                    //console input

use std::{any::type_name_of_val, io};//get labrury for can we type 

fn input(){
    println!("What is your name?");
    let mut input: String = String::new();//create a empty string for type inside it

    io::stdin().read_line(&mut input).expect("failed to read line");//use the labrary and read what you type as input and if it can't read the line display "failed to read line"
    println!("how old are you?");
    let mut input2 = String::new();
    
    io::stdin().read_line(&mut input2).expect("was a wrong");
    println!("Your name is: {} and your age is :{}", input,input2);
}


//some methodes in rust 

fn methodes(){
    let string_number = "32";
    let integer_number:i32 = string_number.parse().unwrap(); //change the type from string ton number if it have a problem it stop this function
    let trim = string_number.trim();//remove spases 
    println!("{}", integer_number + 2 );
    println!("{}", type_name_of_val(&string_number));//use it to know the type of variable

    println!("{}","u32".to_string());//change str to string

    let x: Box<i32> = Box::new(5); //use it to store data in heap memory
    println!("{}", *x); //dereference the box to get the value
    let s1 = String::from("hello");
    let s2 = &s1; //borrow s1
    println!("{}", s2); //use the borrowed value
    panic!("This is a panic!"); //stop the program with a message
}
fn String(){
    let mut s = String::new(); //create a new empty string
    s.push_str("hello"); //add a string to the end
    s.push('!'); //add a character to the end
    s += "world"; //concatenate a string



    let s2 = s.replace("world", "rust"); //replace a substring
    println!("{}", s2); //print the modified string
    let s1 = s.as_str(); //convert String to &str


    println!("{}", s); //print the string




    let mut hello = String::from("hello,");
    let world = String::from("world");
    let s = hello + &world;//&world is a reference to world so we dont take ownership of world

    let h = &hello[0..1]; //get a substring from index 0 to 1 and convert it to String
    println!("{}", h);

    println!("{}", s);

    for c in s.chars() { //iterate over the characters of the string
        println!("{}", c);
    }

    println!("{}", "Length of s2: {}", s2.len()); //get the length of the string in bytes
}

fn Array(){
    let mut arr = [1, 2, 3, 4, 5]; //create an array of integers
    arr[0] = 10; //modify the first element
    println!("{:?}", arr); //print the array

    let len = arr.len(); //get the length of the array
    println!("Length of array: {}", len);

    for i in 0..len { //iterate over the indices of the array
        println!("Element at index {}: {}", i, arr[i]);
    }

    for element in arr.iter() { //iterate over the elements of the array
        println!("Element: {}", element);
    }
    let size = std::mem::size_of_val(&arr); //get the size of the array in bytes
    println!("Size of array in bytes: {}", size);

    let list:[i32;100]= [0;100]; //create an array of 100 integers initialized to 0
    println!("{:?}",list);

    let names = [String::from("Marwan"),"Mouhamed".to_string()];
    let name0 = names.get(0); //get the first element using get method
}

fn tuble(){
    let tup: (i32, f64, u8) = (500, 6.4, 1); //create a tuple with different types
    let (x, y, z) = tup; //destructure the tuple into variables
    println!("The value of y is: {}", y); //print the second element

    let five_hundred = tup.0; //access the first element using dot notation
    let six_point_four = tup.1; //access the second element using dot notation
    let one = tup.2; //access the third element using dot notation

    println!("The value of six_point_four is: {}", six_point_four); //print the second element

    let (k,m,n);
    (k,m,n) = (1,2,3);
    println!("k: {}, m: {}, n: {}", k, m, n);

}



fn main() {
    // input();
    methodes();
    // variables();
}

//assert_eq!(x, 3) ;//use it for test if x equal 3 if not it stop the program
