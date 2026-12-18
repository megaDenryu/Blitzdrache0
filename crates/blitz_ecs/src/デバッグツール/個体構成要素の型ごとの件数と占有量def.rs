//! @purpose @external @contract 個体構成要素の型ごとの件数と占有量: 計器と予算の会計が型ごとの量を読むための1行(契約26)。
//! 人が読む名前は `std::any::type_name` が返すRustの型の文字列であり、登録情報としての表示名は Issue #49 の範囲外である。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 個体構成要素の型ごとの件数と占有量 {
    型の名前: &'static str,
    件数: usize,
    占有量のバイト数: usize,
}

impl 個体構成要素の型ごとの件数と占有量 {
    pub fn from格納先<T: crate::個体構成要素>(格納先: &crate::個体構成要素格納先<T>) -> Self {
        Self {
            型の名前: std::any::type_name::<T>(),
            件数: 格納先.件数(),
            占有量のバイト数: 格納先.占有量のバイト数(),
        }
    }

    pub fn 型の名前(&self) -> &'static str {
        self.型の名前
    }

    pub fn 件数(&self) -> usize {
        self.件数
    }

    pub fn 占有量のバイト数(&self) -> usize {
        self.占有量のバイト数
    }
}
