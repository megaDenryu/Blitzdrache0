//! @explain @purpose 版付きエディターチャンクソースが運ぶ建物配置1件の型と、配置一覧の検査。担当するのは、
//! 建物配置の直列化の形と、識別子の重複・有限でない数値の2つを拒む判定である。
//!
//! 識別子の空を判定しないのは、`配置識別子`の読み取りが正準化と空の拒否を済ませているためである。
//! 重複を正準化した文字列で判定するのは、下流の種・描画・物理が同じ文字列で同じ配置を指すためである。
//!
//! 形式版1と形式版2が同じ形で建物配置を持つため、版ごとの型はこの1つを共有する。

use std::collections::HashSet;

use serde::Deserialize;

use super::エディターチャンクソースのファイルdef::エディターチャンクソースのファイル;
use super::配置識別子def::配置識別子;
use crate::error::アセットのコンパイルError;
use crate::実行時形式へのコンパイル::建物定義ID;

#[derive(Debug, Deserialize)]
#[allow(non_snake_case)]
pub(crate) struct 建物配置ソース {
    pub(crate) 配置識別子: 配置識別子,
    pub(crate) 建物定義ID: 建物定義ID,
    pub(crate) チャンク原点からの東メートル: f32,
    pub(crate) チャンク原点からの南メートル: f32,
    pub(crate) 向きラジアン: f32,
}

pub(super) fn check建物配置一覧(一覧: &[建物配置ソース], ファイル: &エディターチャンクソースのファイル<'_>) -> Result<(), アセットのコンパイルError> {
    let mut 出会った配置識別子 = HashSet::new();
    for 配置 in 一覧 {
        if !出会った配置識別子.insert(配置.配置識別子.文字列()) {
            return Err(ファイル.to読み込み失敗のerror(format!("建物配置の識別子{}が重複している", 配置.配置識別子)));
        }
        if !配置.チャンク原点からの東メートル.is_finite() || !配置.チャンク原点からの南メートル.is_finite() || !配置.向きラジアン.is_finite() {
            return Err(ファイル.to読み込み失敗のerror(format!("建物配置{}に有限でない数値がある", 配置.配置識別子)));
        }
    }
    Ok(())
}
