//! @contract @see type-metrics と conform の型の分量の経過観察が、implブロックを定義へ引き当てるときに、クレートの境目を越えて同名の型へ寄せないことの仕様。
//! 参照: `xtask/src/型の分量/定義の索引def.rs` の冒頭と `xtask/src/型の分量/型の経路.rs` の冒頭。`.claude/規約/検査とコード健康診断.md` の「機械的強制（変更禁止の設定）」の type-metrics の識別鍵

use crate::型の分量::実装の行::実装Kind;

use super::型の分量のimplの帰属test準備::{実装の見本, 期待する引き当て, 見本を確かめる};

#[test]
fn implは実装ブロックのあるクレートの外の同名の定義へ帰属させずxtaskの中のimplは別のクレートの型へ寄せない() {
    let 見本一覧 = [
        実装の見本 {
            名前: "固有のimplは別のクレートに同名の定義があっても同じクレートの定義に帰属する",
            定義のファイル一覧: &["crates/a/src/far/def.rs", "crates/b/src/def.rs"],
            実装ブロックのファイル: "crates/a/src/near/impl.rs",
            種類: 実装Kind::固有,
            経路: "設定",
            取り込み: "use crate::far::設定;\n",
            期待: 期待する引き当て::所在が決まる("crates/a/src/far/def.rs::設定"),
        },
        実装の見本 {
            名前: "xtaskの外のimplはxtaskの中の同名の型を実装対象の候補にしない",
            定義のファイル一覧: &["crates/a/src/def.rs", "xtask/src/def.rs"],
            実装ブロックのファイル: "crates/b/src/impl.rs",
            種類: 実装Kind::トレイト,
            経路: "設定",
            取り込み: "use a::設定;\n",
            期待: 期待する引き当て::所在が決まる("crates/a/src/def.rs::設定"),
        },
        実装の見本 {
            名前: "xtaskの中のimplは別のクレートの型へ寄せない",
            定義のファイル一覧: &["crates/a/src/def.rs", "xtask/src/def.rs"],
            実装ブロックのファイル: "xtask/src/impl.rs",
            種類: 実装Kind::トレイト,
            経路: "設定",
            取り込み: "use a::設定;\n",
            期待: 期待する引き当て::候補を1つに絞れない(None),
        },
    ];
    for 見本 in &見本一覧 {
        見本を確かめる(見本);
    }
}
