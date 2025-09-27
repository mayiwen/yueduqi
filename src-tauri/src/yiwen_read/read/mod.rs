use std::io::{self, BufRead, BufReader};
use std::path::{Display, PathBuf};
/// 被迭代的对象
use std::{fmt, fs, string};

pub fn get_reader(path: &'static str) -> Result<BufReader<fs::File>, String> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(_) => return Err("读取文件出错".to_string()),
    };
    let reader: BufReader<fs::File> = BufReader::new(file);
    Ok(reader)
}

fn get_reader_lines(reader: BufReader<fs::File>) -> usize {
    reader.lines().count()
}

#[test]
fn test() {
    let reader = get_reader("C:\\Users\\mayiwen\\Desktop\\my.txt");
    let reader: BufReader<fs::File> = match reader {
        Ok(file) => file,
        Err(_) => {
            panic!("读取文件出错")
        }
    };
    let lines = reader.lines().enumerate();
    for (index, line) in lines {
        println!("进入了循环: {:?}", index);
        let str_ret = line;
        let str = match str_ret {
            Ok(str) => str,
            Err(_) => "发生了错误".to_string(),
        };
        println!("{}", str)
    }
}

fn get_next_page() {}
