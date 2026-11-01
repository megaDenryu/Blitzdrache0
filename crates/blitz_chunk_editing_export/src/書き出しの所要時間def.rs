//! 書き出しの所要時間: 変換・ソースを書く・焼くの3つの工程にかかった時間。呼び手がログへ書く。

use std::time::Duration;

/// 書き出しの所要時間とは、変換にかかった時間と、ソースを書くのにかかった時間と、焼くのにかかった時間の組のことである。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct 書き出しの所要時間 {
    変換にかかった時間: Duration,
    ソースを書くのにかかった時間: Duration,
    焼くのにかかった時間: Duration,
}

impl 書き出しの所要時間 {
    /// 変換にかかった時間を置き換える。
    #[must_use]
    pub fn with変換にかかった時間(self, 時間: Duration) -> Self {
        Self { 変換にかかった時間: 時間, ..self }
    }

    /// ソースを書くのにかかった時間を置き換える。
    #[must_use]
    pub fn withソースを書くのにかかった時間(self, 時間: Duration) -> Self {
        Self {
            ソースを書くのにかかった時間: 時間, ..self
        }
    }

    /// 焼くのにかかった時間を置き換える。
    #[must_use]
    pub fn with焼くのにかかった時間(self, 時間: Duration) -> Self {
        Self {
            焼くのにかかった時間: 時間, ..self
        }
    }

    /// 世界のファイルをチャンクのソースへ変換するのにかかった時間。
    pub fn 変換にかかった時間(&self) -> Duration {
        self.変換にかかった時間
    }

    /// チャンクのソースと目録をファイルへ書くのにかかった時間。
    pub fn ソースを書くのにかかった時間(&self) -> Duration {
        self.ソースを書くのにかかった時間
    }

    /// コンパイラが実行時形式へ焼くのにかかった時間。
    pub fn 焼くのにかかった時間(&self) -> Duration {
        self.焼くのにかかった時間
    }
}
