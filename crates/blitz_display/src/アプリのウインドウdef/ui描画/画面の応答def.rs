use super::再描画の要求;

pub struct 画面の応答<操作> {
    操作list: Vec<操作>,
    再描画の要求: 再描画の要求,
}

impl<操作> 画面の応答<操作> {
    pub fn new(操作list: Vec<操作>, 再描画の要求: 再描画の要求) -> Self {
        Self { 操作list, 再描画の要求 }
    }

    pub fn 再描画の要求(&self) -> 再描画の要求 {
        self.再描画の要求
    }

    pub fn into操作(self) -> Vec<操作> {
        self.操作list
    }
}
