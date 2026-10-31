//! 組んだ成果物: 開発中のビルドの cargo の出力から選んだ、エディターの実行ファイル・エンジンの共有DLL・ゲームのDLLと、それぞれのデバッグ情報(PDB)。
//!
//! 3つの成果物がそろわなければ作れない。1つでも欠けると、置き場へ並べる前に失敗で終わる。

use blitz_file::絶対ファイルパス;

use super::json値def::json値;
use super::コンパイラの成果物def::コンパイラの成果物;
use super::外部の道具の呼び出しerrordef::外部の道具の呼び出しError;
use crate::インストーラーの組み立て::エディターの実行ファイルのクレート;
use crate::本番の漏れの検査::禁じるdlldef::{ゲームのDLLのファイル名, 共有DLLのファイル名};

const 道具の名前: &str = "cargo build";

pub(super) struct 組んだ成果物 {
    エディターの実行ファイル: 絶対ファイルパス,
    エンジンの共有dll: 絶対ファイルパス,
    ゲームのdll: 絶対ファイルパス,
    デバッグ情報list: Vec<絶対ファイルパス>,
}

impl 組んだ成果物 {
    /// cargo の標準出力(1行に1つのJSON)から、3つの成果物を選ぶ。
    pub(super) fn try_fromcargoの出力(出力: &str) -> Result<Self, 外部の道具の呼び出しError> {
        let エディターのクレート名 = エディターの実行ファイルのクレート::クレート名().to_string();
        let (mut エディター, mut 共有dll, mut ゲームのdll, mut デバッグ情報list) = (None, None, None, Vec::new());
        for 行 in 出力.lines().filter(|行| !行.trim().is_empty()) {
            let 知らせ = json値::try_parse表記(行).map_err(|理由| 外部の道具の呼び出しError::出力を読めない { 道具: 道具の名前, 事由: format!("{理由}: {行}") })?;
            let Some(成果物) = コンパイラの成果物::try_from知らせ(&知らせ)? else {
                continue;
            };
            if let Some(実行ファイル) = 成果物.実行ファイル().filter(|_| 成果物.クレート名() == エディターのクレート名) {
                エディター = Some(実行ファイル.clone());
            } else if let Some(dll) = 成果物.find_dll(共有DLLのファイル名) {
                共有dll = Some(dll.clone());
            } else if let Some(dll) = 成果物.find_dll(ゲームのDLLのファイル名) {
                ゲームのdll = Some(dll.clone());
            } else {
                continue;
            }
            for pdb in 成果物.デバッグ情報list().filter(|pdb| !デバッグ情報list.contains(*pdb)).cloned().collect::<Vec<_>>() {
                デバッグ情報list.push(pdb);
            }
        }
        let 欠けた = |何を: &str| 外部の道具の呼び出しError::出力を読めない { 道具: 道具の名前, 事由: format!("{何を}を組んだ知らせ(compiler-artifact)が無い") };
        Ok(Self {
            エディターの実行ファイル: エディター.ok_or_else(|| 欠けた("エディターの実行ファイル"))?,
            エンジンの共有dll: 共有dll.ok_or_else(|| 欠けた("エンジンの共有DLL"))?,
            ゲームのdll: ゲームのdll.ok_or_else(|| 欠けた("ゲームのDLL"))?,
            デバッグ情報list,
        })
    }

    pub(super) fn エディターの実行ファイル(&self) -> &絶対ファイルパス {
        &self.エディターの実行ファイル
    }

    pub(super) fn エンジンの共有dll(&self) -> &絶対ファイルパス {
        &self.エンジンの共有dll
    }

    pub(super) fn ゲームのdll(&self) -> &絶対ファイルパス {
        &self.ゲームのdll
    }

    /// 3つの成果物のデバッグ情報。
    pub(super) fn デバッグ情報list(&self) -> &[絶対ファイルパス] {
        &self.デバッグ情報list
    }
}
