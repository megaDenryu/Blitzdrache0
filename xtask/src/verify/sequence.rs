//! 検証列の実行係。ログの出力係とログのパスを保持し、段を順に走らせて終了コードを返す。
//!
//! conformを関数の呼び出しでなく子プロセスとして走らせるのは、conformの出力もほかの段と同じ経路でログへ入れる
//! ためである。関数の呼び出しのままだと、その出力だけが端末へ直接出てログに残らない。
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

/// xtask自身の命令として走らせる段の一覧。規約検査を先に置くのは、実行時間が最も短く、落ちる場合に最も早く落とせるためである。
/// Graphiteの生成物の照合を規約検査の次に置くのは、規約検査が生成物を見出しで見分けて検査から外すだけであり、本文の手編集はこの段でしか捕まらないためである。
/// 設計の検証(design-verify)を規約検査の直後に置くのは、この段がソースの文字列だけを読んでビルドもアセットも要らず短く終わるためと、
/// 規約検査が抽出器の受理する正規形を強制した後でなければ、設計関係の抽出漏れで公理の答えが未決定へ倒れて反例を見落とすためである。
/// 生成物の取り揃えをそこへ続けるのは、cloneした直後の作業ツリーにglTFが指す共有バッファが1件も無く、
/// 揃える前にtestの段まで進むとアセットを読む試験がまとめて落ちるためである。
const 自分の実行ファイルで走らせる段の一覧: [&str; 4] = ["conform", "design-verify", "graphite-check", "supply-source-assets"];

/// cargoで走らせる段の一覧。実行時間の短い検査ほど前に置き、落ちる場合は早く落とす。fmtはコンパイルを伴わないためcheckより前に置く。
const 検証列の手順一覧: [(&str, &[&str]); 4] = [
    ("fmt", &["fmt", "--all", "--check"]),
    ("check", &["check", "--workspace"]),
    ("clippy", &["clippy", "--all-targets", "--features", "editor_server/typescript", "--", "-D", "warnings"]),
    ("test", &["test", "--workspace", "--no-fail-fast", "--features", "editor_server/typescript"]),
];

pub struct 検証列の実行係 {
    出力係: 端末とログの両方へ流す出力係,
    ログのパス: 絶対ファイルパス,
    指定: 検証の指定,
}

impl 検証列の実行係 {
    pub fn try_ログを開いて作る(ログのパス: 絶対ファイルパス) -> Result<Self, 検証列Error> {
        let 出力係 = 端末とログの両方へ流す出力係::try_ログのファイルを開く(&ログのパス)?;
        Ok(Self {
            出力係, ログのパス, 指定: 検証の指定::途中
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
        for 段の名前 in 自分の実行ファイルで走らせる段の一覧 {
            if !self.try_自分の実行ファイルの段を走らせる(段の名前)? {
                return Ok(ExitCode::FAILURE);
            }
            // 足場の試験の段を conform の次に置くのは、実行時間が短く、足場の試験が残っている場合に早く落とせるためである。
            if 段の名前 == "conform" && self.指定.足場の試験の段を含むか() && !self.try_自分の実行ファイルの段を走らせる("scaffold-check")? {
                return Ok(ExitCode::FAILURE);
            }
        }
        for (段の名前, cargo引数) in 検証列の手順一覧 {
            let mut 命令 = Command::new("cargo");
            命令.args(cargo引数).args(self.指定.cargoの段へ足す引数(段の名前));
            if !self.try_段を走らせて結果を告げる(段の名前, &format!("cargo {段の名前}"), &mut 命令)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        self.出力係.try_標準出力へ行を流す("[xtask] 検証列すべて成功")?;
        Ok(ExitCode::SUCCESS)
    }

    fn try_自分の実行ファイルの段を走らせる(&self, 段の名前: &str) -> Result<bool, 検証列Error> {
        let 自分の実行ファイル = std::env::current_exe().map_err(検証列Error::自分の実行ファイルの場所を読めなかった)?;
        let mut 命令 = Command::new(自分の実行ファイル);
        命令.arg(段の名前);
        self.try_段を走らせて結果を告げる(段の名前, 段の名前, &mut 命令)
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
