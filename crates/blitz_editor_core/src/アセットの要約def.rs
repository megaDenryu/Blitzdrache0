use blitz_design::M不変Data;
use std::any::Any;
use std::fmt::Debug;
use std::sync::Arc;

/// アセットの要約とは、ファイルの種類が求めた不変の値を、元の型を消して共有する値のことである。
#[derive(Debug, Clone)]
pub struct アセットの要約 {
    中身: Arc<dyn 要約の中身>,
}

impl アセットの要約 {
    /// ファイルの種類が求めた、等値比較できる不変の値(`M不変Data`)を共有できる形に包む。
    pub fn new<中身: Any + Send + Sync + Debug + Eq + M不変Data>(中身: 中身) -> Self {
        Self { 中身: Arc::new(中身) }
    }

    /// 指定した型が中身の型と同じなら、その中身を借りる。
    pub fn as中身<中身: Any>(&self) -> Option<&中身> {
        let 中身: &dyn Any = self.中身.as_ref();
        中身.downcast_ref()
    }
}

impl PartialEq for アセットの要約 {
    fn eq(&self, 比較先: &Self) -> bool {
        self.中身.等しいか(比較先.中身.as_ref())
    }
}

impl Eq for アセットの要約 {}

trait 要約の中身: Any + Send + Sync + Debug {
    fn 等しいか(&self, 比較先: &dyn Any) -> bool;
}

impl<中身: Any + Send + Sync + Debug + Eq> 要約の中身 for 中身 {
    fn 等しいか(&self, 比較先: &dyn Any) -> bool {
        比較先.downcast_ref::<Self>().is_some_and(|比較先| self == 比較先)
    }
}
