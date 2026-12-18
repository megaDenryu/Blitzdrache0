//! @explain @purpose TRSの成分Kind: ジョイントのローカル姿勢の3つの成分(平行移動・回転・スケール)のどれかを指す値。アニメーションクリップを作るときのエラーで、どの成分のチャンネルに問題があるかを示すために使う。

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TRSの成分Kind {
    平行移動,
    回転,
    スケール,
}
