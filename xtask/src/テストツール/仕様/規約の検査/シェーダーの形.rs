//! シェーダーの原文の形の検査が、正典式の写しの式が消えたことと、式の書き戻しを違反にすることを確かめる。
//! 参照: `xtask/src/conform/シェーダーの形.rs` の冒頭(正典式のGPUの写しはCPU正本と同じ演算の順で書くという契約)
//! 参照: `_doc/設計/xtaskの検査器と道具の細かい仕様.md`「1. 規約の検査(cargo xtask conform)」

use crate::conform::シェーダーの形::{table, ファイル1つを検査する};

use std::error::Error;

use blitz_file::相対ファイルパス;

use crate::conform::error::規約検査Error;
use crate::conform::シェーダーの束縛::シェーダーの属性::try_写しの束縛の属性を読む;
use crate::conform::リポジトリの中のソースの読み手def::リポジトリの中のソースの読み手;
use crate::テストの一時ディレクトリdef::テストの一時ディレクトリ;
use crate::リポジトリのパス::リポジトリの中のパス;

const 契約: table::原文の形の契約 = table::原文の形の契約 {
    パス: "shaders/検査.slang",
    在るべき文字列一覧: &["float v = wrap(a);"],
    在ってはならない文字列一覧: &["if (abs(v) > pi)"],
    守るもの: "検査",
};

#[test]
fn 正典式のgpuの写しの式が消えてコメントにしか残っていなければ違反になる() {
    assert_eq!(ファイル1つを検査する(&契約, "// float v = wrap(a);\n    float v = a;\n").len(), 1);
}

#[test]
fn 在ってはならない式を書き戻した行は違反として行番号つきで落ちる() {
    let 違反一覧 = ファイル1つを検査する(&契約, "    float v = wrap(a);\n    if (abs(v) > pi)\n");
    assert_eq!(違反一覧.len(), 1);
    assert_eq!(違反一覧[0].行番号, Some(2));
}

#[test]
fn 直前の行が別の宣言なら属性を借りない() -> Result<(), Box<dyn Error>> {
    let 一時 = テストの一時ディレクトリ::try_new()?;
    let リポジトリ = リポジトリの中のパス::ルートから組み立てる(一時.ディレクトリ().clone());
    let 内容 = "[[vk::binding(4, 3)]] TextureCube diffuseIrradianceTexture;\nSamplerState diffuseIrradianceSampler;\n";
    let コピー = リポジトリ.このディレクトリ().相対ファイルパスを繋ぐ(&相対ファイルパス::try_from斜線で区切った表記("shaders/検査.slang")?);
    コピー.try_親のディレクトリを作って一時ファイル経由で書き込む(内容.as_bytes())?;
    let 読み手 = リポジトリの中のソースの読み手::new(&リポジトリ);
    assert!(
        matches!(try_写しの束縛の属性を読む(&読み手, "shaders/検査.slang", "diffuseIrradianceSampler"), Err(規約検査Error::束縛の属性が無い { .. })),
        "直前の別の宣言の番号を借りた"
    );
    Ok(())
}
