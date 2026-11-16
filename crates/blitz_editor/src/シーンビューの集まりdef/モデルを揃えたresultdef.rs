//! モデルを揃えたResult: 描く前にモデルの表示を揃えた結果。揃えを断られた理由と、まだ視点を寄せていないモデルの境界箱の組。

use blitz_engine::世界の境界箱;
use blitz_model_editing_view::モデルの表示Error;

/// モデルを揃えたResultとは、モデルの表示を揃えたときに断られた理由(断られなければ無い)と、映すモデルの識別子が前に視点を寄せたモデルと替わったときの、モデルの境界箱(寄せるときだけ在る)の組のことである。断られた理由は複製できないため、設計解釈マーカーを付けない。
#[derive(Debug)]
pub(crate) struct モデルを揃えたResult {
    断られた理由: Option<モデルの表示Error>,
    寄せる箱: Option<世界の境界箱>,
}

impl モデルを揃えたResult {
    /// 断られた理由と、寄せる箱から作る。
    pub(super) fn new(断られた理由: Option<モデルの表示Error>, 寄せる箱: Option<世界の境界箱>) -> Self {
        Self { 断られた理由, 寄せる箱 }
    }

    /// 断られた理由と、寄せる箱に分ける。
    pub(crate) fn into断られた理由と寄せる箱(self) -> (Option<モデルの表示Error>, Option<世界の境界箱>) {
        (self.断られた理由, self.寄せる箱)
    }
}
