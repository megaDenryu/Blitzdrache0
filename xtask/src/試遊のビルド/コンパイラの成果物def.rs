//! コンパイラの成果物: cargo の `--message-format json-render-diagnostics` が出す `compiler-artifact` の1件。組んだクレートの名前と、そのクレートが作ったファイルのパスを持つ。
//!
//! パスは cargo が実際に作ったファイルを名指す。古いファイルを名前で探さず、この知らせから選ぶのは、前の回の成果物を取り違えないためである。

use blitz_file::{拡張子, 絶対ファイルパス};

use super::json値def::json値;
use super::外部の道具の呼び出しerrordef::外部の道具の呼び出しError;

const 道具の名前: &str = "cargo build";
const 成果物の知らせの種類: &str = "compiler-artifact";

pub(super) struct コンパイラの成果物 {
    クレート名: String,
    実行ファイル: Option<絶対ファイルパス>, // 実行ファイルを作らないクレートでは None
    ファイルlist: Vec<絶対ファイルパス>,    // クレートが作った全部のファイル(DLL・インポートライブラリ・PDB など)
}

impl コンパイラの成果物 {
    /// cargo の出力の1行を読んだ値から作る。成果物の知らせでなければ None である。成果物の知らせなのに形が違えば断る。
    pub(super) fn try_from知らせ(知らせ: &json値) -> Result<Option<Self>, 外部の道具の呼び出しError> {
        if 知らせ.find項目("reason").and_then(json値::as文字列) != Some(成果物の知らせの種類) {
            return Ok(None);
        }
        let 読めない = |事由: &str| 外部の道具の呼び出しError::出力を読めない { 道具: 道具の名前, 事由: format!("{成果物の知らせの種類}の{事由}") };
        let クレート名 = 知らせ.find項目("target").and_then(|対象| 対象.find項目("name")).and_then(json値::as文字列).ok_or_else(|| 読めない("target.name が無い"))?;
        let ファイル名の並び = 知らせ.find項目("filenames").and_then(json値::as配列).ok_or_else(|| 読めない("filenames が無い"))?;
        let mut ファイルlist = Vec::new();
        for 名前 in ファイル名の並び {
            ファイルlist.push(Self::try_パスにする(名前.as文字列().ok_or_else(|| 読めない("filenames に文字列でない項目がある"))?)?);
        }
        let 実行ファイル = 知らせ.find項目("executable").and_then(json値::as文字列).map(Self::try_パスにする).transpose()?;
        Ok(Some(Self { クレート名: クレート名.to_string(), 実行ファイル, ファイルlist }))
    }

    fn try_パスにする(パス: &str) -> Result<絶対ファイルパス, 外部の道具の呼び出しError> {
        絶対ファイルパス::try_from起動引数(パス).map_err(|理由| 外部の道具の呼び出しError::出力のパスを決められなかった { 道具: 道具の名前, 理由 })
    }

    pub(super) fn クレート名(&self) -> &str {
        &self.クレート名
    }

    pub(super) fn 実行ファイル(&self) -> Option<&絶対ファイルパス> {
        self.実行ファイル.as_ref()
    }

    /// 作ったファイルのうち、名前がこの名前のDLL。名前は大文字と小文字を区別せずに比べる。
    pub(super) fn find_dll(&self, ファイル名: &str) -> Option<&絶対ファイルパス> {
        self.ファイルlist.iter().find(|パス| パス.この拡張子を持つか(拡張子::new("dll")) && パス.名前の表記().eq_ignore_ascii_case(ファイル名))
    }

    /// 作ったファイルのうち、デバッグ情報(PDB)。
    pub(super) fn デバッグ情報list(&self) -> impl Iterator<Item = &絶対ファイルパス> {
        self.ファイルlist.iter().filter(|パス| パス.この拡張子を持つか(拡張子::new("pdb")))
    }
}
