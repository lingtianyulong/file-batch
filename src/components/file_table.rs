use gpui_kit::component::table::{Column, TableDelegate, TableState};
use gpui_kit::{App, Context, IntoElement, Window};
// use std::ops::Range;

pub struct FileData {
    pub name: String,      // 文件名
    pub modified: String,  // 最后修改时间
    pub file_type: String, // 文件类型
    pub size: String,      // 文件大小
}

// // struct MyData {,
//     pub modified: String,
// }

// struct MyData {
//     id: usize,
//     name: String,
//     age: u32,
//     email: String,
// }

pub struct FileDataTable {
    data: Vec<FileData>,
    columns: Vec<Column>,
}

impl FileDataTable {
    pub fn new() -> Self {
        Self {
            data: vec![
                // MyData {
                //     id: 1,
                //     name: "John".to_string(),
                //     age: 30,
                //     email: "john@example.com".to_string(),
                // },
                // MyData {
                //     id: 2,
                //     name: "Jane".to_string(),
                //     age: 25,
                //     email: "jane@example.com".to_string(),
                // },
            ],
            columns: vec![
                Column::new("name", "名称").width(150.).sortable(),
                Column::new("modified", "修改日期").width(150.).sortable(),
                Column::new("file_type", "类型").width(100.).sortable(),
                Column::new("size", "大小").width(100.).sortable(),
            ],
        }
    }
}

impl TableDelegate for FileDataTable {
    fn columns_count(&self, _: &App) -> usize {
        self.columns.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        self.data.len()
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        self.columns[col_ix].clone()
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let row = &self.data[row_ix];
        let col = &self.columns[col_ix];

        match col.key.as_ref() {
            // "id" => row.id.to_string(),
            "name" => row.name.clone(),
            "modified" => row.modified.clone(),
            "file_type" => row.file_type.clone(),
            "size" => row.size.clone(),
            _ => "".to_string(),
        }
    }
}

// // Create the table
// let delegate = MyTableDelegate::new();
// let state = cx.new(|cx| TableState::new(delegate, window, cx));
