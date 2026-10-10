//! 本体の種別ごとに、本体内で数える行の判定と、数え終わった結果を何の観測にするかを決める。

use super::observation::観測;
use super::メンバーの行;
use super::型の経路::自己型の経路;
use super::実装の行::実装Kind;
use super::宣言の分量def::宣言の分量;

pub enum 本体Kind {
    構造体,
    列挙,
    実装(実装Kind),
}

impl 本体Kind {
    pub fn 数える対象か(&self, 行: &str) -> bool {
        match self {
            Self::構造体 => メンバーの行::フィールド定義か(行),
            Self::列挙 => メンバーの行::列挙の選択肢の開始か(行),
            Self::実装(_) => メンバーの行::メソッド定義か(行),
        }
    }

    /// 宣言の文字列は、構造体と列挙なら型名そのものであり、implブロックなら実装対象として書かれた経路である。
    pub fn to観測(&self, 宣言の文字列: String, 件数: usize) -> 観測 {
        match self {
            Self::構造体 => 観測::型定義 {
                型名: 宣言の文字列,
                分量: 宣言の分量::構造体のフィールド数(件数),
            },
            Self::列挙 => 観測::型定義 {
                型名: 宣言の文字列,
                分量: 宣言の分量::列挙の選択肢数(件数),
            },
            Self::実装(種類) => 観測::実装ブロック {
                自己型の経路: 自己型の経路::from文字列(&宣言の文字列),
                種類: *種類,
                メソッド数: 件数,
            },
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn 種別ごとに数える行が変わる() {
        assert!(本体Kind::構造体.数える対象か("    件数: usize,"));
        assert!(!本体Kind::実装(実装Kind::固有).数える対象か("    件数: usize,"));
        assert!(本体Kind::実装(実装Kind::固有).数える対象か("    pub fn 数える(&self) {"));
        assert!(本体Kind::列挙.数える対象か("    値なし,"));
        assert!(!本体Kind::列挙.数える対象か("    #[error(\"説明\")]"));
    }

    #[test]
    fn 種別ごとに観測の種類が変わる() {
        let 観測 = 本体Kind::構造体.to観測("台帳".to_string(), 3);
        assert!(matches!(
            観測,
            観測::型定義 {
                分量: 宣言の分量::構造体のフィールド数(3), ..
            }
        ));
        let 観測 = 本体Kind::列挙.to観測("観測".to_string(), 2);
        assert!(matches!(
            観測,
            観測::型定義 {
                分量: 宣言の分量::列挙の選択肢数(2), ..
            }
        ));
    }
}
