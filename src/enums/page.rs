/// 页面枚举
/// 用于表示应用中的不同页面。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// 页面枚举
pub enum Page {
    Files,   // 文件管理
    Batch,   // 批处理
    Search,  // 文件搜索
    Tools,   // 工具箱
    Setting, // 设置
}
