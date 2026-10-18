//! 太陽天頂区間の仕様の回帰テスト。
//! 参照: `_doc/設計/エンジンのAPI/blitz_engineのAPI_描画の準備.md`「4.4 太陽天頂区間」

use crate::sky::{太陽天頂区間, 間引きの刻みの設定};
use crate::テストツール::太陽天頂区間test準備::calc区間識別;

#[test]
fn 値域の上端はいちばん上の区間に入る() {
    struct 上端の見本 {
        名前: &'static str,
        区間の数: u16,
    }
    #[rustfmt::skip]
    let 見本一覧 = [
        上端の見本 { 名前: "200区間", 区間の数: 200 },
        上端の見本 { 名前: "4区間", 区間の数: 4 },
    ];
    let 失敗一覧: Vec<String> = 見本一覧
        .iter()
        .filter_map(|見本| {
            let 実際 = calc区間識別(1.0, 見本.区間の数);
            (実際 != 見本.区間の数 - 1).then(|| format!("見本「{}」: 天頂余弦+1が区間{実際}へ入った", 見本.名前))
        })
        .collect();
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}

#[test]
fn 区間の数以上の識別から区間を作ると拒まれる() {
    let 設定 = 間引きの刻みの設定::fromテストの区間の数(200);
    assert!(太陽天頂区間::try_from識別(199, 設定).is_ok());
    assert!(太陽天頂区間::try_from識別(200, 設定).is_err());
}
