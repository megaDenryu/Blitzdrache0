//! @explain @contract @rejected @purpose エンジン材質名: エディターが地表材質へ付けた、エンジン側の材質を指す名前。担当するのは、
//! 名前として成立しない文字列(空・空白だけ・前後に空白を持つもの)を持てなくすることと、名前を運ぶ経路から生の文字列を消すことである。
//!
//! 裸の`String`で運ばないのは、材質名・ファイル名・表示名が同じ型になり、取り違えても型が通るためである。
//! 生の文字列へ戻るのはファイル名の組み立てと直列化の境界だけであり、その入口を`文字列`に限る。

use super::エンジン材質名の生成error::エンジン材質名の生成Error;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct エンジン材質名(String);

impl エンジン材質名 {
    pub fn try_new(文字列: &str) -> Result<Self, エンジン材質名の生成Error> {
        if 文字列.trim().is_empty() {
            return Err(エンジン材質名の生成Error::材質名が空);
        }
        if 文字列.trim() != 文字列 {
            return Err(エンジン材質名の生成Error::材質名の前後に空白がある(文字列.to_string()));
        }
        Ok(Self(文字列.to_string()))
    }

    /// @contract 境界: ファイル名の組み立てと直列化だけがこのメソッドを通る。
    pub fn 文字列(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for エンジン材質名 {
    fn fmt(&self, 出力: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        出力.write_str(&self.0)
    }
}
