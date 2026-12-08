use softfern_calc::platform::app_icon_ico;
fn main() {
    std::fs::create_dir_all("packaging/windows").ok();
    std::fs::write("packaging/windows/softfern-calc.ico", app_icon_ico()).expect("write ico");
    println!("wrote packaging/windows/softfern-calc.ico");
}
