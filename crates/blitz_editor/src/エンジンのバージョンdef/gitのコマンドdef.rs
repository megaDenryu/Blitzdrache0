//! @purpose @contract git のコマンドを、決まったフォルダーで別のプロセスとして呼び、標準出力を読む境界。エンジンのバージョンを読む工程と、新しいプロジェクトを作る工程が使う。
//! 呼び手は終わりまで待つので、ランチャーのイベントループのスレッドからは呼ばない(`git fetch` は数秒から数十秒かかる)。

use blitz_design::M不変Data;
use blitz_editor_core::絶対ディレクトリパス;
use std::process::Command;

/// @explain Gitのコマンドとは、git を呼ぶフォルダーを持ち、そのフォルダーで git を呼んで標準出力を読む口のことである。
#[derive(Debug, Clone)]
pub(crate) struct Gitのコマンド {
    フォルダー: 絶対ディレクトリパス,
}
impl M不変Data for Gitのコマンド {}

#[derive(Debug, thiserror::Error)]
pub(crate) enum Gitの標準出力のreadError {
    #[error("git を起動できなかった(git が入っていないか、PATH に無い): {0}")]
    起動できない(std::io::Error),
    #[error("git {引数} が失敗で終わった(終了コード {終了コード:?}): {標準エラー出力}")]
    失敗で終わった { 引数: String, 終了コード: Option<i32>, 標準エラー出力: String },
    #[error("git の標準出力が UTF-8 でない: {0}")]
    文字が読めない(#[from] std::string::FromUtf8Error),
}

impl Gitのコマンド {
    pub(crate) fn fromフォルダー(フォルダー: 絶対ディレクトリパス) -> Self {
        Self { フォルダー }
    }
    pub(crate) fn フォルダー(&self) -> &絶対ディレクトリパス {
        &self.フォルダー
    }
    /// @explain git を引数で呼び、終わるまで待って、標準出力の前後の空白を除いた文字列を返す。0以外の終了コードは失敗として返す。
    pub(crate) fn try_read標準出力(&self, 引数list: &[&str]) -> Result<String, Gitの標準出力のreadError> {
        let 出力 = self.コマンドを組む(引数list).output().map_err(Gitの標準出力のreadError::起動できない)?;
        if !出力.status.success() {
            return Err(Gitの標準出力のreadError::失敗で終わった {
                引数: 引数list.join(" "),
                終了コード: 出力.status.code(),
                標準エラー出力: String::from_utf8_lossy(&出力.stderr).trim().to_owned(),
            });
        }
        Ok(String::from_utf8(出力.stdout)?.trim().to_owned())
    }
    /// @explain git を引数で呼び、終了コードが0かを答える。`git merge-base --is-ancestor` のように、終了コードで真偽を答えるコマンドに使う。起動できなかったときだけ失敗を返す。
    pub(crate) fn try_成功で終わるか(&self, 引数list: &[&str]) -> Result<bool, Gitの標準出力のreadError> {
        let 終わり方 = self.コマンドを組む(引数list).status().map_err(Gitの標準出力のreadError::起動できない)?;
        Ok(終わり方.success())
    }
    // @external Windows では、ウインドウを持たないランチャーから git を呼ぶと、そのたびにコンソールのウインドウが一瞬開く。作るプロセスのフラグ CREATE_NO_WINDOW(0x08000000)で開かないようにする。
    fn コマンドを組む(&self, 引数list: &[&str]) -> Command {
        let mut コマンド = Command::new("git");
        コマンド.args(引数list).current_dir(self.フォルダー.外部の道具へ渡すパス());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const ウインドウを作らないフラグ: u32 = 0x0800_0000;
            コマンド.creation_flags(ウインドウを作らないフラグ);
        }
        コマンド
    }
}
