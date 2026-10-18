//! type-metrics と conform の型の分量の台帳が、implブロックを定義へ引き当てるときに、証明できない帰属を推測しないことの仕様。
//! 参照: `xtask/src/型の分量/定義の索引def.rs` の冒頭と `xtask/src/型の分量/型の経路.rs` の冒頭。CLAUDE.md「機械的強制」の type-metrics の識別鍵
//!
//! 反証の要は、同じ名前の定義が2つあり、implが物理的に近い方でなく経路の指す方に属する形である。
//! ファイルやディレクトリの近さで選ぶ実装なら近い方へ誤って加算するため、この形が近さの規則の混入を止める。
//! 実装ブロック自身のファイルに同名の定義がある形も同じ理由で並べる。同じファイルの定義を経路より先に
//! 確定根拠にする実装は、`impl crate::far::def::設定`をそのファイルの`設定`へ誤って加算するためである。

use super::型の分量の引き当てtest準備::{
    実装ブロック1件を引き当てる, 決まった所在の文字列, 種類を指定した実装ブロック1件を引き当てる, 設定を定義したファイル一覧から索引を組む
};
use crate::型の分量::実装の行::実装Kind;
use crate::型の分量::実装ブロックの引き当てdef::実装ブロックの引き当て;

#[test]
fn 同じ名前の定義が2つあるときimplの実装対象の経路が指す方に帰属しファイルの近さでは選ばない() {
    let 索引 = 設定を定義したファイル一覧から索引を組む(&["a/src/near/def.rs", "a/src/far/def.rs"]);
    let 引き当て = 実装ブロック1件を引き当てる(&索引, "a/src/near/impl.rs", "crate::far::def::設定", "");
    assert_eq!(決まった所在の文字列(引き当て), "a/src/far/def.rs::設定");
}

#[test]
fn implが短い名前だけを書いたときそのファイルのuseが持ち込んだ経路が指す定義に帰属し近さでは選ばない() {
    let 索引 = 設定を定義したファイル一覧から索引を組む(&["a/src/near/def.rs", "a/src/far/def.rs"]);
    let 引き当て = 実装ブロック1件を引き当てる(&索引, "a/src/near/impl.rs", "設定", "use crate::far::def::設定;\n");
    assert_eq!(決まった所在の文字列(引き当て), "a/src/far/def.rs::設定");
}

#[test]
fn implと同じファイルに同名の定義があっても経路が別の定義を指していれば経路が指す方へ帰属する() {
    let 索引 = 設定を定義したファイル一覧から索引を組む(&["a/src/near/def.rs", "a/src/far/def.rs"]);
    let 引き当て = 実装ブロック1件を引き当てる(&索引, "a/src/near/def.rs", "crate::far::def::設定", "");
    assert_eq!(決まった所在の文字列(引き当て), "a/src/far/def.rs::設定");
}

#[test]
fn 経路が定義の在り処まで書かれていなければどちらかへ寄せず引き当てられなかった候補として返す() {
    let 索引 = 設定を定義したファイル一覧から索引を組む(&["a/src/near/def.rs", "a/src/far/def.rs"]);
    let 引き当て = 実装ブロック1件を引き当てる(&索引, "a/src/near/impl.rs", "crate::far::設定", "");
    let 実装ブロックの引き当て::定義の候補を1つに絞れない(実装ブロック) = 引き当て else {
        panic!("経路が定義のファイルを指していないのに1つへ絞った");
    };
    assert_eq!(実装ブロック.候補の文字列(), "a/src/near/def.rs::設定 / a/src/far/def.rs::設定");
}

#[test]
fn 経路を綴ったimplはその経路が解けないとき同じファイルの定義を根拠にせず引き当てられなかった候補として返す() {
    let 索引 = 設定を定義したファイル一覧から索引を組む(&["a/src/near/def.rs", "a/src/far/def.rs"]);
    let 引き当て = 実装ブロック1件を引き当てる(&索引, "a/src/near/def.rs", "crate::far::設定", "");
    assert!(matches!(引き当て, 実装ブロックの引き当て::定義の候補を1つに絞れない(_)));
}

#[test]
fn xtaskの外のimplはxtaskの中の同名の型を実装対象の候補にしない() {
    let 索引 = 設定を定義したファイル一覧から索引を組む(&["crates/a/src/def.rs", "xtask/src/def.rs"]);
    let 引き当て = 種類を指定した実装ブロック1件を引き当てる(&索引, 実装Kind::トレイト, "crates/b/src/impl.rs", "設定", "use a::設定;\n");
    assert_eq!(決まった所在の文字列(引き当て), "crates/a/src/def.rs::設定");
    let xtaskの中の引き当て = 種類を指定した実装ブロック1件を引き当てる(&索引, 実装Kind::トレイト, "xtask/src/impl.rs", "設定", "use a::設定;\n");
    assert!(matches!(xtaskの中の引き当て, 実装ブロックの引き当て::定義の候補を1つに絞れない(_)));
}

// 反証: 固有の実装の候補に別のクレートの同名の定義を残すと、再公開の経路で取り込んだ型のimplを絞れずに計測から落とす。
#[test]
fn 固有のimplは別のクレートに同名の定義があっても同じクレートの定義へ帰属する() {
    let 索引 = 設定を定義したファイル一覧から索引を組む(&["crates/a/src/far/def.rs", "crates/b/src/def.rs"]);
    let 引き当て = 実装ブロック1件を引き当てる(&索引, "crates/a/src/near/impl.rs", "設定", "use crate::far::設定;\n");
    assert_eq!(決まった所在の文字列(引き当て), "crates/a/src/far/def.rs::設定");
}
