//! @explain @purpose @contract @rejected @coupled 部品定義: 1つの部品が宣言する接合点の束。
//!
//! 名前の一意性をこの型が確認するのは、組み立て規則が接合点を名前で指すためである。同じ名前が2つあると、
//! 規則が指す先が実行時まで決まらない。接合点が1件以上あることをここで求めないのは、その規則の正本が
//! 入力契約(部品の契約)の側にあり、2箇所へ書くと片方だけを直した食い違いが出るためである。

use crate::joint::{接合点, 接合点の生成Error, 接合点名};

#[derive(Debug, Clone, PartialEq)]
pub struct 部品定義 {
    接合点一覧: Vec<接合点>,
}

impl 部品定義 {
    pub fn try_new(接合点一覧: Vec<接合点>) -> Result<Self, 接合点の生成Error> {
        for (添字, 接合点) in 接合点一覧.iter().enumerate() {
            let 先に同名がある = 接合点一覧[..添字].iter().any(|先の接合点| 先の接合点.名前() == 接合点.名前());
            if 先に同名がある {
                return Err(接合点の生成Error::接合点の名前が重複している {
                    名前: 接合点.名前().文字列().to_string()
                });
            }
        }
        Ok(Self { 接合点一覧 })
    }

    pub fn 接合点一覧(&self) -> &[接合点] {
        &self.接合点一覧
    }

    /// @explain @contract 名前で接合点を引く。名前が部品の中で一意であることをこの型が確認してあるため、答えは高々1つである。
    pub fn find接合点(&self, 名前: &接合点名) -> Option<&接合点> {
        self.接合点一覧.iter().find(|接合点| 接合点.名前() == 名前)
    }

    pub fn 接合点数(&self) -> usize {
        self.接合点一覧.len()
    }
}
