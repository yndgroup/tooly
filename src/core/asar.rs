use std::path::Path;

use asar_rs::{AsarFile, create_package};

use crate::{ToolyResult, common::ToolyError};

// asar
pub struct Asar {}

// impl asar
impl Asar {
    // extract
    pub fn extract<P>(input: P, output: P) -> ToolyResult<bool>
    where
        P: AsRef<Path>,
    {
        if input.as_ref().exists() == false {
            return Err(ToolyError::new("input path not exists"));
        }
        if input.as_ref().is_file() == false {
            return Err(ToolyError::new("input path is not file"));
        }
        // if output.as_ref().file_name() {
        //     return Err(ToolyError::new("output path is file"));
        // }
        if output.as_ref().exists() == false {
            // return Err(ToolyError::new("output path not exists"));
            std::fs::create_dir_all(output.as_ref())
                .map_err(|err| ToolyError::new(&format!("{}", err)))?;
        }
        // extract asar
        let mut reader = AsarFile::open("app.asar").unwrap();
        reader.extract_all("output_dir").unwrap();

        Ok(true)
    }

    // pack
    pub fn pack<P>(input: P, output: P) -> ToolyResult<bool>
    where
        P: AsRef<Path>,
    {
        // pack asar
        // let mut writer = AsarWriter::new();
        // writer.add_file("file.txt", Path::new("file.txt")).unwrap();
        // writer.write("out.asar").unwrap();

        let ret = create_package("output_dir", "app.asar");
        println!("{:?}", ret);
        Ok(true)
    }
}
