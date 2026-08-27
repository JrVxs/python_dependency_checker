use std::fmt;

pub struct ReqList {
    reqs: Vec<Vec<String>>,
}

impl fmt::Display for ReqList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let vec = &self.reqs;

        for (_i, list) in vec.iter().enumerate() {
            write!(f, "[")?;
            for (j, req) in list.iter().enumerate() {
                if j != 0 {
                    write!(f, ", ")?;
                }
                write!(f, "{}", req)?;
            }
            write!(f, "] \n")?;
        }
        write!(f, "")
    }
}
#[test]
fn parse_python_req_txt_file() {
    let packages: ReqList;
    packages = find_lines("fastapi==2.3.1");
    assert_eq!(packages.reqs, [["fastapi"]]);
}

pub fn find_lines(content: &str) -> ReqList {
    let mut results: ReqList = ReqList { reqs: Vec::new() };
    for line in content.lines() {
        let split_line: Vec<String> = line
            .split("==")
            .map(|item: &str| item.to_string())
            .collect();
        results.reqs.push(split_line);
    }
    return results;
}
