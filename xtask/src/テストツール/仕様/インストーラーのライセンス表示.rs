//! インストーラーに入れる第三者のライセンス表示が、ライセンスを決められなかったクレートを黙って落とさないことの仕様。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断9」と `xtask/src/インストーラーの組み立て/ライセンス表示の生成の警告def.rs` の冒頭

use crate::インストーラーの組み立て::インストーラーの組み立てError;
use crate::インストーラーの組み立て::パッケージ名def::パッケージ名;
use crate::インストーラーの組み立て::ライセンス表示の生成の警告def::ライセンス表示の生成の警告;
use crate::インストーラーの組み立て::ワークスペースのクレート名の一覧def::ワークスペースのクレート名Set;

const 自身と第三者の警告: &str = "warning: unable to synthesize license expression for 'blitz_math 0.1.0': no license\nother line\nwarning: unable to synthesize license expression for 'foo 1.2.3': x\n";

fn 警告(文: &str) -> ライセンス表示の生成の警告 {
    ライセンス表示の生成の警告::from標準エラー(文.as_bytes())
}

#[test]
fn ライセンスを決められなかった第三者のクレートが1つでもあればワークスペース自身のクレートを除いてその名前を挙げて失敗する() {
    let 自身 = ワークスペースのクレート名Set::from名前(&["blitz_math"]);
    match 警告(自身と第三者の警告).checkライセンスを決められなかった第三者のクレートが無いこと(&自身) {
        Err(インストーラーの組み立てError::ライセンスを決められなかったクレートがある { クレート名の一覧 }) => {
            assert_eq!(クレート名の一覧, vec![パッケージ名::from定数("foo")])
        }
        その他 => panic!("第三者のクレート foo だけを挙げた失敗になるはずが {その他:?} になった"),
    }
}

#[test]
fn ライセンスを決められなかったとする警告のクレートの名前が読めないときは通さず失敗にする() {
    let 自身 = ワークスペースのクレート名Set::from名前(&[]);
    let 結果 = 警告("warning: unable to synthesize license expression for '': x\n").checkライセンスを決められなかった第三者のクレートが無いこと(&自身);
    assert!(matches!(結果, Err(インストーラーの組み立てError::パッケージ名として受けられない { .. })));
}
