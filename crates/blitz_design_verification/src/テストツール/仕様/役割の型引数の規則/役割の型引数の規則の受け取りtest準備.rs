//! @explain 型引数の数を役割が受け取るかを、役割ごとに数 n-1・n・n+1・n+2 の4つで検査する見本。

use crate::関数の役割;

// @explain @contract 役割1件の期待。型引数の数を n-1・n・n+1・n+2 の順に受け取るかの真偽を持つ。役割の一覧は全部の一覧と同じである。
fn 役割ごとの受け取りの見本一覧() -> [(関数の役割, [bool; 4]); 10] {
    [
        (関数の役割::M解釈関数, [false, true, false, false]),
        (関数の役割::M射影関数, [false, true, false, false]),
        (関数の役割::M状態遷移関数, [false, true, true, false]),
        (関数の役割::Mコマンドで決まる状態遷移関数, [false, true, false, false]),
        (関数の役割::M読むだけの入力で決まる状態遷移関数, [false, true, false, false]),
        (関数の役割::M読むだけの入力とParameterで決まる状態遷移関数, [false, true, false, false]),
        (関数の役割::M問い合わせを伴う状態遷移関数, [false, true, false, false]),
        (関数の役割::M読むだけの入力で決まる問い合わせを伴う状態遷移関数, [false, true, false, false]),
        (関数の役割::M問い合わせを伴う評価関数, [false, true, false, false]),
        (関数の役割::Mステートマシンを通さない書き換え関数, [false, true, false, false]),
    ]
}

// @explain 表の役割の一覧が全部の一覧と同じで、各役割の受け取りが期待と一致するかを検査し、食い違いを文で返す。
pub(super) fn 役割ごとの受け取りの失敗一覧() -> Vec<String> {
    let 表 = 役割ごとの受け取りの見本一覧();
    let mut 失敗一覧 = Vec::new();
    if 表.map(|(役割, _)| 役割) != 関数の役割::全部の一覧() {
        失敗一覧.push("役割ごとの受け取りの表の役割が全部の一覧と違う".to_string());
    }
    for (役割, 期待) in 表 {
        let 必須の数 = 役割.型引数の数();
        let 実際 = [必須の数 - 1, 必須の数, 必須の数 + 1, 必須の数 + 2].map(|数| 役割.型引数の数を受け取れるか(数));
        if 実際 != 期待 {
            失敗一覧.push(format!("役割「{}」: 数 n-1・n・n+1・n+2 の受け取り {期待:?} に対して {実際:?}", 役割.名前()));
        }
    }
    失敗一覧
}
