fn main() {
    println!("cargo:rerun-if-changed=ui/app-window.slint");
    println!("cargo:rerun-if-changed=ui/second_window.slint"); // слежение за зависимостями

    slint_build::compile("ui/app-window.slint").expect("Slint build failed");
}
