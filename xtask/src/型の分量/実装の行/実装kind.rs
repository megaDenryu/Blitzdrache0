//! @purpose @explain implブロックの種類。固有の実装か、トレイトの実装かのどちらかである。
//!
//! 種類を見分けるのは、固有の実装は定義と同じクレートにしか書けず、同じ名前の定義が別のクレートにあってもその定義を
//! 候補から外せるためである。トレイトの実装は、自前のトレイトを別のクレートの型へ実装する形があるため、クレートで候補を絞れない。

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum 実装Kind {
    固有,
    トレイト,
}

impl 実装Kind {
    pub fn 定義が同じクレートにあるか(self) -> bool {
        matches!(self, Self::固有)
    }
}
