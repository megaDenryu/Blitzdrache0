//! 採取条件から、固定構図を描かせるアプリの起動指定を組む工程。受け取るのは採取条件、返すのは起動指定である。
//!
//! 構図を決める選択肢は全部の採取で同じであり、条件ごとに変わるのは立てる旗だけである。
//! 構図の側をここ1箇所に持つのは、採取ごとに書くと1つの採取だけ別の構図で撮った絵を突き合わせるためである。

use crate::acceptance::{アプリの起動指定, 描画フレーム数};
use crate::遠景::plan::採取の条件::採取条件;

const 枚数: 描画フレーム数 = 描画フレーム数::new(360);

impl 採取条件 {
    pub(super) fn to起動指定(&self) -> アプリの起動指定 {
        let mut 指定 = アプリの起動指定::fromシーンと枚数(crate::場所巡りの起動::シーン名, 枚数)
            .選択肢を足す("--streaming")
            .値を持つ選択肢を足す("--streaming-preload-radius", "8")
            .値を持つ選択肢を足す("--streaming-ram-limit", "536870912")
            .値を持つ選択肢を足す("--streaming-vram-limit", "536870912")
            .値を持つ選択肢を足す("--streaming-loader-workers", "1")
            .値を持つ選択肢を足す("--game", "fox_tour")
            .値を持つ選択肢を足す("--camera-yaw", "180")
            .値を持つ選択肢を足す("--camera-pitch", "-11.0107")
            .値を持つ選択肢を足す("--time-of-day", "43200")
            .選択肢を足す("--no-taa")
            .選択肢を足す("--no-auto-exposure")
            .値を持つ選択肢を足す("--depth-prepass", "equal");
        if self.局所可視性を使わない {
            指定 = 指定.選択肢を足す("--no-ssao");
        }
        if self.遠景影を使わない {
            指定 = 指定.選択肢を足す("--no-distant-shadow");
        }
        if self.後処理を使わない {
            指定 = 指定.選択肢を足す("--no-post");
        }
        if self.影可視度を可視化する {
            指定 = 指定.選択肢を足す("--debug-shadow-loss");
        }
        if self.影のキャスターを使わない {
            指定 = 指定.選択肢を足す("--no-shadow-casters");
        }
        if self.明示境界を使わない {
            指定 = 指定.選択肢を足す("--no-explicit-shadow-bands");
        }
        指定
    }
}
