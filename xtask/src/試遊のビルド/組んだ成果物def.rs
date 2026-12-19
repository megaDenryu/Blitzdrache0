//! @explain @contract 組んだ成果物: 開発中のビルドの cargo の出力から選んだ、本体のエディターの実行ファイル・開発用のエディターの実行ファイル・エンジンの共有DLL・ゲームのDLLと、それぞれのデバッグ情報(PDB)。
//!
//! 4つの成果物がそろわなければ作れない。1つでも欠けると、フォルダーへ並べる前に失敗で終わる。
//! 選ぶ手がかりは、試遊のビルドの宣言の2つの実行ファイルの名前(cargo の知らせの `target.name`)と、ゲームのDLLのパッケージの名前から導いたDLLのファイル名と、共有DLLのファイル名である。

use blitz_file::{ファイル名, 絶対ファイルパス};

use super::cargoの出力def::Cargoの出力;
use super::外部の道具の呼び出しerror::外部の道具の呼び出しError;
use super::試遊のビルドの宣言def::試遊のビルドの宣言;
use crate::開発中のビルドのdllのファイル名::共有DLLのファイル名;

pub(super) struct 組んだ成果物 {
    エディターの実行ファイル: 絶対ファイルパス,
    開発用のエディターの実行ファイル: 絶対ファイルパス,
    エンジンの共有dll: 絶対ファイルパス,
    ゲームのdll: 絶対ファイルパス,
    デバッグ情報list: Vec<絶対ファイルパス>,
}

impl 組んだ成果物 {
    /// @explain cargo の出力(1行に1つのJSONの知らせ)から、宣言が名指す4つの成果物を選ぶ。
    pub(super) fn try_from_cargoの出力(出力: &Cargoの出力, 宣言: &試遊のビルドの宣言) -> Result<Self, 外部の道具の呼び出しError> {
        let (エディターの実行ファイルの名前, 開発用のエディターの実行ファイルの名前) = (宣言.エディターの実行ファイル(), 宣言.開発用のエディターの実行ファイル());
        let (共有dllの名前, ゲームのdllの名前) = (const { ファイル名::new(共有DLLのファイル名) }, 宣言.ゲームのDLLのファイル名());
        let (mut エディター, mut 開発用のエディター, mut 共有dll, mut ゲームのdll, mut デバッグ情報list) = (None, None, None, None, Vec::new());
        for 成果物 in 出力.try_to成果物list()? {
            if let Some(実行ファイル) = 成果物.実行ファイル().filter(|_| 成果物.クレート名() == エディターの実行ファイルの名前) {
                エディター = Some(実行ファイル.clone());
            } else if let Some(実行ファイル) = 成果物.実行ファイル().filter(|_| 成果物.クレート名() == 開発用のエディターの実行ファイルの名前) {
                開発用のエディター = Some(実行ファイル.clone());
            } else if let Some(dll) = 成果物.find名前のdll(&共有dllの名前) {
                共有dll = Some(dll.clone());
            } else if let Some(dll) = 成果物.find名前のdll(ゲームのdllの名前) {
                ゲームのdll = Some(dll.clone());
            } else {
                continue;
            }
            for デバッグ情報 in 成果物.iterデバッグ情報().filter(|情報| !デバッグ情報list.contains(*情報)).cloned().collect::<Vec<_>>() {
                デバッグ情報list.push(デバッグ情報);
            }
        }
        let 欠けた = |成果物名: &str| 外部の道具の呼び出しError::出力を読めない {
            道具: Cargoの出力::道具の名前,
            事由: format!("{成果物名}を組んだ知らせ(compiler-artifact)が無い"),
        };
        Ok(Self {
            エディターの実行ファイル: エディター.ok_or_else(|| 欠けた("エディターの実行ファイル"))?,
            開発用のエディターの実行ファイル: 開発用のエディター.ok_or_else(|| 欠けた("開発用のエディターの実行ファイル"))?,
            エンジンの共有dll: 共有dll.ok_or_else(|| 欠けた("エンジンの共有DLL"))?,
            ゲームのdll: ゲームのdll.ok_or_else(|| 欠けた("ゲームのDLL"))?,
            デバッグ情報list,
        })
    }

    pub(super) fn エディターの実行ファイル(&self) -> &絶対ファイルパス {
        &self.エディターの実行ファイル
    }

    pub(super) fn 開発用のエディターの実行ファイル(&self) -> &絶対ファイルパス {
        &self.開発用のエディターの実行ファイル
    }

    pub(super) fn エンジンの共有dll(&self) -> &絶対ファイルパス {
        &self.エンジンの共有dll
    }

    pub(super) fn ゲームのdll(&self) -> &絶対ファイルパス {
        &self.ゲームのdll
    }

    /// @explain 4つの成果物のデバッグ情報。
    pub(super) fn デバッグ情報list(&self) -> &[絶対ファイルパス] {
        &self.デバッグ情報list
    }
}
