use std::any::Any;

fn main() {

    shuntyard("10+2*8".to_string());
    println!("success");
}


fn shuntyard(postfix : String)  {


    let mut stack : Vec<char> = Vec::new();
    let mut output : Vec<char> = Vec::new();

    
    for c in postfix.trim().chars() {
        

        if  c.to_string().parse::<u8>().is_ok() {

            output.push(c);


        } else if ['+', '-', '*', '/'].contains(&c) {

            if stack.len() >= 1 {

                let cache = stack.pop().unwrap();
                if c == '+' || c == '-' {
                    
                    match cache{

                        '+' | '-' => {
                            output.push(cache); 
                            stack.push(c)},

                        '*' | '/' => {
                            output.push(cache); 
                            stack.push(c)},
                        
                        _ => panic!() 



                    }

                } else if c == '*' || c == '/' {
                    
                    match cache{

                        '+' | '-' => {
                            output.push(c); 
                            stack.push(cache)},

                        '*' | '/' => {
                            output.push(cache); 
                            stack.push(c)},
                        
                        _ => panic!() 



                    }

                }

            } else {


                stack.push(c);

            }
            println!("a")  

        }


        

    }

    for &mut c in &mut stack {

        output.push(c)


    }


        
    println!("{:?}", stack);
    println!("{:?}", output);

}




    
