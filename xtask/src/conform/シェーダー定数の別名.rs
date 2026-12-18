//! @coupled @purpose @explain @see シェーダー定数の宣言が1箇所に閉じていることの検査。受け取るのは無し(対象の表がここにある)、
//! 返すのは自前の宣言を持ち続けているシェーダーの違反一覧である。
//!
//! フレームの定数を読む側が自分で構造体と`ConstantBuffer`を書くと、宣言の並びが正本と食い違っても
//! コンパイルは通り、値化けとしてしか現れない。とりわけ「正本の先頭だけを別の構造体として読む」書き方は、
//! 正本の先頭に何を置くかをバイト配置の暗黙契約にしてしまう。この検査は、取り込む側が宣言を持たないことを機械的に見る
//! (参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「分離の形」)。

#[path = "シェーダー定数の別名/table.rs"]
mod table;

use super::リポジトリの中のソースの読み手def::リポジトリの中のソースの読み手;
use std::path::{Path, PathBuf};

use super::error::規約検査Error;
use super::violation::違反;
use table::{取り込む側, 検査対象一覧};

/// @contract @explain ビューとパスのセット(set0)でフレームの定数を指す番号。この番号へ自前の`ConstantBuffer`を結ぶ宣言が
/// 取り込む側に残っていたら違反とする。
const フレーム定数の束縛番号一覧: [u32; 3] = [0, 1, 2];

pub fn try_全シェーダーを検査する(読み手: &リポジトリの中のソースの読み手) -> Result<Vec<違反>, 規約検査Error> {
    let mut 違反一覧 = Vec::new();
    for 対象 in &検査対象一覧 {
        let 内容 = 読み手.try_読む(Path::new(対象.パス))?;
        違反一覧.extend(find自前の宣言(対象, &内容));
        違反一覧.extend(find取り込みの欠落(対象, &内容));
    }
    Ok(違反一覧)
}

fn find自前の宣言(対象: &取り込む側, 内容: &str) -> Vec<違反> {
    let mut 違反一覧 = Vec::new();
    for 番号 in フレーム定数の束縛番号一覧 {
        let 宣言 = format!("[[vk::binding({番号}, 0)]]");
        for (行番号, _) in 内容.lines().enumerate().filter(|(_, 行)| 行.trim_start().starts_with(&宣言)) {
            違反一覧.push(違反::行単位(
                PathBuf::from(対象.パス),
                行番号 + 1,
                format!("フレームの定数(binding{番号})を自前で宣言している。宣言の正本のモジュールをimportする"),
            ));
        }
    }
    違反一覧
}

fn find取り込みの欠落(対象: &取り込む側, 内容: &str) -> Vec<違反> {
    let mut 違反一覧 = Vec::new();
    for モジュール in 対象.取り込むモジュール一覧 {
        let 取り込み = format!("import {モジュール};");
        if !内容.lines().any(|行| 行.trim() == 取り込み) {
            違反一覧.push(違反::ファイル単位(PathBuf::from(対象.パス), format!("フレームの定数の宣言を持つ{モジュール}をimportしていない")));
        }
    }
    違反一覧
}
