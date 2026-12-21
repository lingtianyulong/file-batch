fn main() {
    #[cfg(target_os = "windows")]
    {
        // 设置 Windows 程序图标, 并编译资源文件
        // 编译后的可执行文件会包含图标资源，同时, 可执行文件的图标也会显示在任务栏中
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon/icon.ico");
        res.compile().expect("Failed to compile resource");
    }
}
