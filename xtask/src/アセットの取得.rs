//! @external @purpose 標準サンプルglTFの取得(DamagedHelmet=M4、Fox=M8のアニメーション付きサンプル)。
//! xtaskはstdのみを保つため、HTTP取得はcurl.exe子プロセス(Windows 11同梱)に委ねる。
//!
//! 取得先の文字列を型の私有にして、取得済みかの判定と取得の実行だけを外へ出す。スモークが同じ文字列を
//! 持ち直していると、取得先を動かしたときに「取得はできるがステージが見つけられない」状態になる。
//!
//! 取得先はソースルートの宣言のどのファイルかで持ち、フォルダーはソースルートの宣言が決める。
//! 取得先を裸の文字列で持って連結を書くと、取得先とアセットの読み手が別々の書き方でルートを組むことになる。

use std::path::Path;
use std::process::{Command, ExitCode};

use blitz_asset_compiler::{ソースルート, 宣言したソース};
use blitz_file::絶対ファイルパス;

/// @explain 本体リポジトリのソースルート。リポジトリのルートから導くため、作業ディレクトリに依存しない。
fn 本体のソースルート() -> ソースルート {
    crate::アセットのコンパイル::リポジトリのソースルート()
}

/// @explain 取得する標準サンプル1件。どこから採ってどこへ置くかを持ち、その保存先の文字列は外へ出さない。
pub struct 標準サンプルの取得対象 {
    取得先: 宣言したソース,
    取得元ディレクトリurl: &'static str,
}

pub const ヘルメットの取得対象: 標準サンプルの取得対象 = 標準サンプルの取得対象 {
    取得先: 宣言したソース::ヘルメットの見本,
    取得元ディレクトリurl: "https://github.com/KhronosGroup/glTF-Sample-Assets/raw/main/Models/DamagedHelmet/glTF-Binary",
};

pub const フォックスの取得対象: 標準サンプルの取得対象 = 標準サンプルの取得対象 {
    取得先: 宣言したソース::キツネの見本,
    取得元ディレクトリurl: "https://github.com/KhronosGroup/glTF-Sample-Assets/raw/main/Models/Fox/glTF-Binary",
};

const 取得対象一覧: [&標準サンプルの取得対象; 2] = [&ヘルメットの取得対象, &フォックスの取得対象];

impl 標準サンプルの取得対象 {
    /// @purpose 既に取得してあるか。取得していない世界でステージを走らせないための判定である。
    pub fn 取得済みか(&self) -> bool {
        self.try_取得先の場所().is_ok_and(|ファイル| ファイル.在るか())
    }

    fn try_取得先の場所(&self) -> Result<絶対ファイルパス, blitz_asset_compiler::アセットの配置Error> {
        本体のソースルート().try_宣言したソースのファイル(self.取得先)
    }

    fn 取得する(&self) -> ExitCode {
        let 取得先 = match self.try_取得先の場所() {
            Ok(ファイル) => ファイル,
            Err(誤り) => {
                eprintln!("[xtask] 取得先を決められない: {誤り}");
                return ExitCode::FAILURE;
            }
        };
        if 取得先.在るか() {
            println!("[xtask] 既に取得済み: {取得先}");
            return ExitCode::SUCCESS;
        }
        if let Err(誤り) = 取得先.親のディレクトリ().try_ディレクトリを作る() {
            eprintln!("[xtask] 取得先ディレクトリの作成に失敗: {誤り}");
            return ExitCode::FAILURE;
        }
        let 取得元url = format!("{}/{}", self.取得元ディレクトリurl, 取得先.名前の表記());
        println!("[xtask] curl.exe -L -f -o {取得先} {取得元url} を実行");
        // @external 前提: curl.exe は別のプロセスであり、生のパスを引数で受け取る。
        let 取得先パス = 取得先.外部の道具へ渡すパス();
        let 起動結果 = Command::new("curl.exe").args(["-L", "-f", "-o"]).arg(取得先パス).arg(&取得元url).status();
        self.取得の結果を告げる(起動結果, 取得先パス)
    }

    fn 取得の結果を告げる(&self, 起動結果: std::io::Result<std::process::ExitStatus>, 取得先パス: &Path) -> ExitCode {
        match 起動結果 {
            Ok(終了状態) if 終了状態.success() => {
                println!("[xtask] 取得成功: {}", 取得先パス.display());
                ExitCode::SUCCESS
            }
            Ok(終了状態) => {
                eprintln!("[xtask] curl.exeが終了コード{終了状態}で失敗した");
                ExitCode::FAILURE
            }
            Err(起動誤り) => {
                eprintln!("[xtask] curl.exeの起動に失敗: {起動誤り}");
                ExitCode::FAILURE
            }
        }
    }
}

pub fn 標準サンプルを取得する() -> ExitCode {
    for 対象 in 取得対象一覧 {
        if 対象.取得する() == ExitCode::FAILURE {
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
