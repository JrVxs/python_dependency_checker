# Python Dependency Checker
Hi, and welcome to my python dependency checker written in Rust. I started this project because the company I worked at wants to develop a program that checks the `requirements.txt` file in python projects to see if the packages are out of date / have active vulnerabilities. While this could have been an internal company project, I have chosen to challenge myself after work to write such a program in the Rust Programming Language. Any feedback is welcome!

## TODOs
- [x] Start with Rust basics through the ["Command Line Applications in Rust" guide](https://rust-cli.github.io/book/index.html)
  - [x] Chapter 1.1
  - [x] Chapter 1.2
  - [x] Chapter 1.3
  - [x] Chapter 1.4
  - [x] Chapter 1.5
  - [x] Chapter 1.6
  - [x] Chapter 1.7
  - [x] Chapter 2.1
  - [x] Chapter 2.2
  - [x] Chapter 2.3
  - [x] Chapter 2.4
  - [x] Chapter 2.5
  - [x] Chapter 2.6
- [ ] Parse `requirements.txt`
- [ ] Perform requests to PyPi for versions / changes
- [ ] Do research / figure out how to properly get vulnerabilities / deprecated versions called out
- [ ] Create a Rust pipeline in Github

## Expansions
- [ ] Async Rust with Tokio (necessary for release)
- [ ] Include other file types (toml file)
- [ ] Include other programming languages / programs (maybe, kinda defeats the purpose of the package)
- [ ] 