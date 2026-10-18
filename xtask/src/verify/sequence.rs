//! 検証列の実行係。ログの出力係とログのパスを保持し、段を順に走らせて終了コードを返す。
//!
//! 段の列と各段の走らせ方は `検証の指定` と `検証の段` が持ち、実行係は列を順に走らせるだけである。
//!
//! 段が落ちたときの行と、全部通ったときの行の文言は読む側との契約である。読む側はログをその行で探すため、
//! 文字列を変えると探せなくなる。参照: `.claude/agents/検証員.md`

use blitz_file::絶対ファイルパス;
use std::process::{Command, ExitCode};

use super::tee::端末とログの両方へ流す出力係;
use super::検証の指定def::検証の指定;
use super::検証列errordef::検証列Error;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "sequence/結末の締めtests.rs"]
mod 結末の締めtests;

pub struct 検証列の実行係 {
    出力係: 端末とログの両方へ流す出力係,
    ログのパス: 絶対ファイルパス,
    指定: 検証の指定,
}

impl 検証列の実行係 {
    pub fn try_ログを開いて作る(ログのパス: 絶対ファイルパス) -> Result<Self, 検証列Error> {
        let 出力係 = 端末とログの両方へ流す出力係::try_ログのファイルを開く(&ログのパス)?;
        Ok(Self {
            出力係,
            ログのパス,
            指定: 検証の指定::途中の検証,
        })
    }

    /// 検証の指定を置き換えた実行係を返す。作った直後の既定は途中の検証である。
    pub fn with検証の指定(self, 指定: 検証の指定) -> Self {
        Self { 指定, ..self }
    }

    /// ログの場所を最初と最後に告げてから段を走らせる。端末の先頭と末尾のどちらを見てもログを開けるようにする。
    ///
    /// ログを開いた後の破れをここで終了コードへ畳んで返すのは、呼び出し側が端末へ直に書く経路を残すと、
    /// その本文がログへ入らず端末の最後の行もログのパスでなくなるためである。参照: PR #83のレビュー
    pub fn ログの場所を告げて全段を走らせる(&self) -> ExitCode {
        let 結果 = self.try_ログの場所を告げてから全段を走らせる();
        self.結末を締めて終了コードへ写す(結果)
    }

    fn try_ログの場所を告げてから全段を走らせる(&self) -> Result<ExitCode, 検証列Error> {
        self.try_ログの場所を告げる()?;
        self.try_全段を走らせる()
    }

    /// 成功・段の失敗・ログを開いた後の破れのどれでも、最後にログのパスを告げてから終了コードへ写す。
    /// 締めの書き込み自体が失敗しても元の結果を握り潰さないため、ここでは早期に返さない。
    ///
    /// 端末への複製が破れたまま終わったなら、段が全部通っていても失敗にする。読む側が端末で見た流れは
    /// 途中で切れており、それを成功として渡すと欠けた流れを全部と誤読させるためである。
    fn 結末を締めて終了コードへ写す(&self, 結果: Result<ExitCode, 検証列Error>) -> ExitCode {
        if let Err(破れ) = &結果 {
            let _ = self.出力係.try_標準エラーへ行を流す(&format!("[xtask] 検証列を走らせられなかった: {破れ}"));
        }
        let 端末の破れ = self.出力係.端末への複製の破れ();
        if let Some(説明) = &端末の破れ {
            let _ = self.出力係.try_標準エラーへ行を流す(&format!("[xtask] 端末への複製が破れたまま終わった: {説明}"));
        }
        let _ = self.try_ログの場所を告げる();
        if 端末の破れ.is_some() {
            return ExitCode::FAILURE;
        }
        結果.unwrap_or(ExitCode::FAILURE)
    }

    fn try_ログの場所を告げる(&self) -> Result<(), 検証列Error> {
        self.出力係.try_標準出力へ行を流す(&format!("[xtask] ログ: {}", 斜線で区切った表記(&self.ログのパス)))
    }

    fn try_全段を走らせる(&self) -> Result<ExitCode, 検証列Error> {
        for 段 in self.指定.段の列() {
            let mut 命令 = 段.try_命令を作る()?;
            if !self.try_段を走らせて結果を告げる(段.名前(), &段.実行の表示(), &mut 命令)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        self.出力係.try_標準出力へ行を流す("[xtask] 検証列すべて成功")?;
        Ok(ExitCode::SUCCESS)
    }

    fn try_段を走らせて結果を告げる(&self, 段の名前: &str, 実行の表示: &str, 命令: &mut Command) -> Result<bool, 検証列Error> {
        self.出力係.try_標準出力へ行を流す(&format!("[xtask] {実行の表示} を実行"))?;
        if self.出力係.try_子プロセスの出力を流す(命令)? {
            return Ok(true);
        }
        self.出力係.try_標準エラーへ行を流す(&format!("[xtask] {段の名前} が失敗した。ここで中断する"))?;
        Ok(false)
    }
}

/// 端末とログへ出すログの場所の表記。区切りを斜線へ揃えるのは、`CARGO_TARGET_DIR`が斜線で、繋いだ側が円記号を足すため、揃えないと1本の文字列に2種類の区切りが混ざるためである。読む側はこの行のパスをそのまま開く。
pub(super) fn 斜線で区切った表記(ログのパス: &絶対ファイルパス) -> String {
    ログのパス.to_string().replace('\\', "/")
}
