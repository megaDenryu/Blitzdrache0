//! @contract @see 設計関係の抽出が、エンティティの識別子の関連型が名指す型を主語にして識別する関係を出し、向きを逆にしないことを守る。
//! 参照: `_doc/設計/設計オントロジー.md`「6.5 定義の式」

use crate::テストツール::設計関係の抽出test準備::{原文から設計関係グラフと抽出の欠けを組む, 関係の表記一覧};

#[test]
fn エンティティの識別子の関連型が名指す型を主語にそのエンティティを目的語にして識別するの関係を出し向きを逆にしない() {
    let 原文 = "pub struct 旅行者ID {\n    値: u64,\n}\n\npub struct 旅行者 {\n    識別子: 旅行者ID,\n}\n\nimpl MEntity for 旅行者 {\n    type 識別子 = 旅行者ID;\n\n    fn 識別子(&self) -> &旅行者ID {\n        &self.識別子\n    }\n}\n";
    let 表記一覧 = 関係の表記一覧(&原文から設計関係グラフと抽出の欠けを組む(&[("crates/blitz_esca/src/旅行者.rs", 原文)]));
    assert!(表記一覧.contains(&"blitz_esca::旅行者::旅行者ID 識別する blitz_esca::旅行者::旅行者".to_string()), "{表記一覧:?}");
    assert!(!表記一覧.contains(&"blitz_esca::旅行者::旅行者 識別する blitz_esca::旅行者::旅行者ID".to_string()), "{表記一覧:?}");
}
