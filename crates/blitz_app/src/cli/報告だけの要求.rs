//! @explain @purpose @contract 描画の設定を1つも読まずに答えられる起動要求を見分ける工程。受け取るのは引数の一覧、返すのは
//! 該当する起動要求である。該当しなければ`None`を返し、呼び出し元がゲーム実行の解析へ進む。
//!
//! ゲーム実行の解析と分けるのは、ここに挙げる要求がウインドウもシーンも露出も1つも読まないためである。
//! 同じ関数で扱うと、描画の設定を組み立ててから捨てる経路が生まれ、描画引数のエラーがこれらの要求でも
//! 失敗として現れる。値を伴う引数を1つも取らないため、走査は語の一致だけで済む。
//!
//! 注意: 選ぶ順はこの一覧の順序であって、CLIに書いた順序ではない。2つ以上を同時に指定した起動が、
//! 書く順によって別の報告を出すことを避けるためである。この順序は今の選び方であり、回帰テストでは固定していない。

use super::起動要求def::起動要求;

/// @explain 報告だけを求める引数を、選ぶ順に並べた一覧。太陽天頂区間の境目通過はGPUを1度も使わず、
/// 残りはウインドウを作らずにウインドウなし実行のGPUだけを使う。
const 選ぶ順の引数一覧: [&str; 4] = ["--report-atmosphere-lut", "--report-distant-environment", "--report-derived-environment", "--report-sun-zenith-crossings"];

/// @explain 一覧の先頭から順に、その引数が引数一覧のどこかに在るかを見る。最初に見つかった引数の要求を返す。
pub(super) fn 報告だけの要求を見分ける(引数一覧: &[String]) -> Option<起動要求> {
    選ぶ順の引数一覧.iter().find(|引数名| 引数一覧.iter().any(|引数値| 引数値 == *引数名)).and_then(|引数名| 起動要求::from報告だけを求める引数(引数名))
}

/// @explain @purpose 引数1つが表す報告だけの要求。
///
/// ワイルドカードの選択肢を持つのは、引数の語がプロセス境界の外から来る値であり、網羅を型で保証できないためである。
impl 起動要求 {
    fn from報告だけを求める引数(引数値: &str) -> Option<Self> {
        match 引数値 {
            "--report-atmosphere-lut" => Some(Self::大気のベイク済み画像報告),
            "--report-distant-environment" => Some(Self::遠方環境報告),
            "--report-derived-environment" => Some(Self::派生表現報告),
            "--report-sun-zenith-crossings" => Some(Self::太陽天頂区間の境目通過の報告),
            _ => None,
        }
    }
}
