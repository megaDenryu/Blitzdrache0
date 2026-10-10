//! 大規模世界計測の条件をCLIから読む。全値の既定は最初の公式実測条件である。

use blitz_file::絶対ディレクトリパス;

use crate::acceptance::検収シーン名;

mod value_read;

use value_read::{try_シーンを読む, 数が読めない誤り文を組み立てる, try_有限値を読む, try_正の数を読む, try_正の有限値を読む};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 大規模世界の計測指定 {
    pub(crate) アセットルート: 絶対ディレクトリパス,
    pub(crate) シーン: 検収シーン名,
    pub(crate) フレーム数: u32,
    pub(crate) 先読み半径: u8,
    pub(crate) ramの上限バイト数: u64,
    pub(crate) vramの上限バイト数: u64,
    pub(crate) ワーカー本数: usize,
    pub(crate) 要求容量: usize,
    pub(crate) 完了容量: usize,
    pub(crate) 始点東: f64,
    pub(crate) 始点南: f64,
    pub(crate) 終点東: f64,
    pub(crate) 終点南: f64,
    pub(crate) 一フレーム移動量: f64,
    pub(crate) 計画だけを表示するか: bool,
}

impl Default for 大規模世界の計測指定 {
    fn default() -> Self {
        Self {
            アセットルート: crate::game_fox_tour::map_generation_check::大規模世界の計測入力パス(),
            シーン: crate::fox_tour_launch::シーン名,
            フレーム数: 1_000,
            先読み半径: 8,
            ramの上限バイト数: 512 * 1024 * 1024,
            vramの上限バイト数: 512 * 1024 * 1024,
            ワーカー本数: 1,
            要求容量: 64,
            完了容量: 4,
            始点東: 0.0,
            始点南: -4_000.0,
            終点東: 0.0,
            終点南: 4_000.0,
            一フレーム移動量: 20.0,
            計画だけを表示するか: false,
        }
    }
}

pub(crate) fn try_引数を読む(引数一覧: &[String]) -> Result<大規模世界の計測指定, String> {
    let mut 指定 = 大規模世界の計測指定::default();
    let mut 残り = 引数一覧.iter();
    while let Some(名前) = 残り.next() {
        if 名前 == "--print-plan" {
            指定.計画だけを表示するか = true;
            continue;
        }
        let 値 = 残り.next().ok_or_else(|| format!("{名前}の次に値が無い"))?;
        match 名前.as_str() {
            "--asset-root" => 指定.アセットルート = 絶対ディレクトリパス::try_from起動引数(値.as_str()).map_err(|理由| format!("{名前}の値{値}を絶対パスにできない: {理由}"))?,
            "--scene" => 指定.シーン = try_シーンを読む(値)?,
            "--frames" => 指定.フレーム数 = try_正の数を読む(名前, 値)?,
            "--preload-radius" => 指定.先読み半径 = 値.parse().map_err(|_| 数が読めない誤り文を組み立てる(名前, 値))?,
            "--ram-limit" => 指定.ramの上限バイト数 = try_正の数を読む(名前, 値)?,
            "--vram-limit" => 指定.vramの上限バイト数 = try_正の数を読む(名前, 値)?,
            "--loader-workers" => 指定.ワーカー本数 = try_正の数を読む(名前, 値)?,
            "--request-capacity" => 指定.要求容量 = try_正の数を読む(名前, 値)?,
            "--completion-capacity" => 指定.完了容量 = try_正の数を読む(名前, 値)?,
            "--route-start-east-meters" => 指定.始点東 = try_有限値を読む(名前, 値)?,
            "--route-start-south-meters" => 指定.始点南 = try_有限値を読む(名前, 値)?,
            "--route-end-east-meters" => 指定.終点東 = try_有限値を読む(名前, 値)?,
            "--route-end-south-meters" => 指定.終点南 = try_有限値を読む(名前, 値)?,
            "--route-meters-per-frame" => 指定.一フレーム移動量 = try_正の有限値を読む(名前, 値)?,
            _ => return Err(format!("知らない引数である: {名前}")),
        }
    }
    // 半径16は1,089チャンクを同時候補にする。これを超える入力は誤指定でメモリ要求を急増させるため拒む。
    if 指定.先読み半径 > 16 {
        return Err("--preload-radiusは16以下でなければならない".to_string());
    }
    Ok(指定)
}
