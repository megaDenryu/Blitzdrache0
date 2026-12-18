//! @explain @purpose テストの一時ディレクトリ: テスト1つが作るファイルを隔離する、OSの一時ディレクトリの下のディレクトリ。テストの終わりに自分が作った場所だけを消す。
//!
//! 起点を `絶対ディレクトリパス::try_osの一時ディレクトリ` にするのは、ルートを作る口を `blitz_file` のルートの作り方へ揃え、作業ディレクトリに依存しないためである。
//! 名前にプロセスの番号と通し番号を入れるのは、並んで走るテストどうしと、前のテストの実行が残した場所とがぶつからないためである。
//! 参照: `_doc/設計/パスの宣言.md`「ルートの作り方」。

use std::error::Error;
use std::sync::atomic::{AtomicU64, Ordering};

use blitz_file::{ディレクトリ名, 相対ディレクトリパス, 絶対ディレクトリパス};

static 次の番号: AtomicU64 = AtomicU64::new(0);

pub(crate) struct テストの一時ディレクトリ(絶対ディレクトリパス);

impl テストの一時ディレクトリ {
    /// @explain OSの一時ディレクトリの下に、このテストだけが使う空のディレクトリを作る。
    pub(crate) fn try_new() -> Result<Self, Box<dyn Error>> {
        let 名前 = ディレクトリ名::try_new(format!("blitz-xtask-test-{}-{}", std::process::id(), 次の番号.fetch_add(1, Ordering::Relaxed)))?;
        let ディレクトリ = 絶対ディレクトリパス::try_osの一時ディレクトリ()?.相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::根().ディレクトリ(名前));
        ディレクトリ.try_ディレクトリを作る()?;
        Ok(Self(ディレクトリ))
    }

    /// @explain このテストだけが使うディレクトリ。テストの準備は、宣言したパスの木をここから組み立てるか、ここへ相対パスを繋いで使う。
    pub(crate) fn ディレクトリ(&self) -> &絶対ディレクトリパス {
        &self.0
    }
}

impl Drop for テストの一時ディレクトリ {
    fn drop(&mut self) {
        if let Err(誤り) = self.0.try_中身ごと消す() {
            eprintln!("テストの一時ディレクトリ{}を消せなかった: {誤り}", self.0);
        }
    }
}
