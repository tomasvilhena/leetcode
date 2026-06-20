use std::fs::File;
use std::io::{self, Read};
use std::collections::HashMap;
use std::result;

struct Result 
{
  test_case: String,
  expected: Vec<i32>,
  found: Vec<i32>,
  is_correct: bool,
}

impl Result 
{
  pub fn new(test_case: String, expected: Vec<i32>, found: Vec<i32>, is_correct: bool) -> Self
  {
    Result 
    {
      test_case,
      expected,
      found,
      is_correct
    }
  }

  pub fn print(&self) 
  {
    println!("+---------Two Sum----------+");
    println!("Test Case: {}", self.test_case);
    println!("Expected answer: {:?}", self.expected);
    println!("Received answer: {:?}", self.found);  
    println!("State of Test: {}", if self.is_correct {"aproved"} else {"refused"});
  }
}

fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> 
{
  nums.iter().enumerate()
    .find_map(|(position1, number1)| 
      {
        nums.iter().enumerate()
          .find(|(position2, number2)| 
            {
              *position2 != position1 &&
              *number1 + **number2 == target
            })
          .map(|(position2, _)| vec![position1 as i32, position2 as i32])
      }).unwrap()
}

fn main() -> io::Result<()> 
{
  let mut file = File::open("./test_cases.txt")?;
  let mut contents = String::new();
  let mut results: Vec<Result> = Vec::new();
  file.read_to_string(&mut contents)?;

  for line in contents.lines() 
  {
    let test_case: Vec<&str> = line.split(':').collect();
    let mut nums_list = test_case[0];
    let mut answer_list = test_case[2];
    let target = test_case[1];

    nums_list = nums_list.trim_end_matches(']');
    nums_list = nums_list.trim_start_matches('[');
    answer_list = answer_list.trim_end_matches(']');
    answer_list = answer_list.trim_start_matches('[');
    
    let mut parsed_nums_list: Vec<i32> = Vec::new();
    let mut parsed_answer_list: Vec<i32> = Vec::new();

    for index in nums_list.split(',') 
    {
      let number: i32 = index.trim().parse().unwrap();
      parsed_nums_list.push(number);
    }

    for index in answer_list.split(',') 
    {
      let number: i32 = index.trim().parse().unwrap();
      parsed_answer_list.push(number);
    }

    let test_result = two_sum(parsed_nums_list.clone(), target.trim().parse().unwrap());
    results.push(Result::new(test_case[0].to_string(), parsed_answer_list.clone(), test_result.clone(), if parsed_answer_list == test_result {true} else {false}));
  }

  for result in results 
  {
    result.print();
  }
  
  Ok(())
}

