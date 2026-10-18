//! CLI既定値とフレーム時間報告フラグの解析を検証する。

use super::{try_引数を解析する, 布モード, 描画対象の走査順, 粒子表示モード, 起動モード, 起動引数の解析Error, 起動要求, 起動設定};
use blitz_file::ルートの生成Error;

use crate::ゲームの既定置き場def::ゲームの既定置き場;

/// 描画実行の要求として解析できることを前提に、起動設定だけを取り出す。
fn 描画設定を解析する(引数一覧: &[String]) -> 起動設定 {
    match try_引数を解析する(引数一覧) {
        Ok(起動要求::描画実行(設定)) => *設定,
        Ok(報告) => panic!("描画実行の要求になるはず(報告の種別{})", 報告.呼び名()),
        Err(誤り) => panic!("有効な引数は解析できるはず: {誤り}"),
    }
}

#[test]
fn 引数なしは既定値を保つ() {
    let 設定 = 描画設定を解析する(&[]);
    assert!(matches!(設定.モード, 起動モード::無期限実行));
    assert_eq!(設定.シーン.安定id().文字列を返す(), "quad");
    assert!(設定.描画対象の並べ方.件数().is_none());
    assert_eq!(設定.描画対象の並べ方.走査順(), 描画対象の走査順::読込順);
    assert!(設定.ライティング.有効);
    assert_eq!(設定.粒子表示, 粒子表示モード::なし);
    assert!(!設定.gpu時間報告);
    assert!(!設定.フレーム時間報告);
    assert!(!設定.gpuメモリ報告);
    assert!(!設定.開発ui初期有効);
    assert!(!設定.フレームダンプ先.書き出すか());
    assert!(設定.ポスト処理有効);
    assert_eq!(設定.露出.値(), 1.0);
    assert_eq!(設定.ブレンド, super::アニメーションのブレンド係数::default());
    assert_eq!(設定.布モード, 布モード::なし);
    assert!(!設定.実表示時間報告);
}

/// 既定置き場を導けない起動でも、シェーダーの入口と実行時アセット置き場を引数で渡せば起動設定を作れ、渡さなければ渡すことを求める失敗になることを固定する。
/// 既定置き場をどう導くかは `ゲームの既定置き場の試験` が一時ディレクトリの木で確かめる。
#[test]
fn 既定置き場を導けなくても引数で渡した置き場を使い渡さなければ失敗する() {
    let 導けない既定 = ゲームの既定置き場::出力先が見つからない(ルートの生成Error::空である);
    let 渡した引数 = ["--shader-source", "shaders/scene.slang", "--asset-root", "assets"].map(String::from);
    assert!(起動設定::try_既定値(&渡した引数, &導けない既定).is_ok());
    let 結果 = 起動設定::try_既定値(&渡した引数[2..], &導けない既定);
    assert!(matches!(結果, Err(起動引数の解析Error::既定置き場を導けない { 選択肢: "--shader-source", .. })), "シェーダーの入口を渡さないのに既定を求めなかった");
    let 結果 = 起動設定::try_既定値(&渡した引数[..2], &導けない既定);
    assert!(matches!(結果, Err(起動引数の解析Error::既定置き場を導けない { 選択肢: "--asset-root", .. })), "実行時アセット置き場を渡さないのに既定を求めなかった");
}

/// 実表示計測は測定対象を乱すため、`--report-frame-times`では有効にならないことを固定する。
#[test]
fn フレーム時間報告だけでは実表示計測を有効にしない() {
    let 設定 = 描画設定を解析する(&["--report-frame-times".to_string()]);
    assert!(設定.フレーム時間報告);
    assert!(!設定.実表示時間報告);
}

#[test]
fn 両方の報告を同時に指定できる() {
    let 引数一覧 = ["--report-frame-times".to_string(), "--report-display-timing".to_string()];
    let 設定 = 描画設定を解析する(&引数一覧);
    assert!(設定.フレーム時間報告);
    assert!(設定.実表示時間報告);
}

#[test]
fn フレーム時間報告と固定フレーム数を解析する() {
    let 引数一覧 = ["--benchmark-frames".to_string(), "600".to_string(), "--report-frame-times".to_string(), "--report-memory".to_string()];
    let 設定 = 描画設定を解析する(&引数一覧);
    assert!(matches!(設定.モード, 起動モード::ベンチ実行 { 描画機会の数: 600 }));
    assert!(設定.フレーム時間報告);
    assert!(設定.gpuメモリ報告);
}

#[test]
fn スモーク用フレーム数をベンチ実行と区別する() {
    let 設定 = 描画設定を解析する(&["--frames".to_string(), "60".to_string()]);
    assert!(matches!(設定.モード, 起動モード::スモーク実行 { 描画機会の数: 60 }));
}

#[test]
fn 描画対象数は1以上だけを受理する() {
    let 有効 = ["--object-count".to_string(), "100".to_string()];
    let 設定 = 描画設定を解析する(&有効);
    assert_eq!(設定.描画対象の並べ方.件数().map(super::描画対象数::to件数), Some(100));

    let 無効 = ["--object-count".to_string(), "0".to_string()];
    assert!(try_引数を解析する(&無効).is_err());
}

/// 走査順の入替は検収の指定であり、指定が無いときは読込順のままであることを固定する。
#[test]
fn 走査順の入替は指定したときだけ逆順になる() {
    let 設定 = 描画設定を解析する(&["--reverse-draw-order".to_string()]);
    assert_eq!(設定.描画対象の並べ方.走査順(), 描画対象の走査順::逆順);
}
