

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

use std::io;//get labrury for can we type 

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
}


fn main() {
    // input();
    methodes();
    // variables();
}
