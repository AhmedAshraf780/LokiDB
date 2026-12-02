mod pager;
mod storage_manager;
use pager::{Pager, Tuple};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut pg = Pager::new();
    for i in 0..7010 {
        pg.add_entry(Tuple {
            key: i,
            value: i + 1,
        })?;
    }

    let res = pg.get_value(50);

    if let Some(value) = res {
        println!("the value of that key is {value}");
    } else {
        println!("This Key is not exists in our db");
    }

    Ok(())
}
