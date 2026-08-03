use anyhow::Result;

#[test]
fn find_a_line() -> Result<()>{
    let mut result = Vec::new();
    find_lines("lorem ipsum\ndolor sit amet", "lorem", &mut result)?;
    assert_eq!(result, b"lorem ipsum\n");
    Ok(())
}

pub fn find_lines(content: &str, pattern: &str, mut writer: impl std::io::Write) -> Result<()>{
    for line in content.lines(){
        if line.contains(pattern){
            writeln!(writer, "{}", line)?;
        }
    }
    Ok(())
}