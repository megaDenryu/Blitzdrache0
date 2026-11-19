//! glTF読込と画像デコードの型付きエラー。
mod scatter;
#[path = "error/ソースのgltfのparseerrordef.rs"]
mod ソースのgltfのparseerrordef;
#[path = "error/ソースのgltfのreaderrordef.rs"]
mod ソースのgltfのreaderrordef;
#[path = "error/ソースのgltfの値の確認errordef.rs"]
mod ソースのgltfの値の確認errordef;
#[path = "error/ソースのファイルのreaderrordef.rs"]
mod ソースのファイルのreaderrordef;
#[path = "error/チャンク目録.rs"]
mod チャンク目録;
#[path = "error/テクスチャの格納errordef.rs"]
mod テクスチャの格納errordef;
#[path = "error/植生の配置errordef.rs"]
mod 植生の配置errordef;
#[path = "error/画像の復号errordef.rs"]
mod 画像の復号errordef;
pub use scatter::散布のコンパイルError;
pub use ソースのgltfのparseerrordef::ソースのglTFのparseError;
pub use ソースのgltfのreaderrordef::ソースのglTFのreadError;
pub use ソースのgltfの値の確認errordef::ソースのglTFの値の確認Error;
pub use ソースのファイルのreaderrordef::ソースのファイルのreadError;
pub(crate) use チャンク目録::チャンク目録のコンパイルError;
pub use テクスチャの格納errordef::テクスチャの格納のコンパイルError;
pub use 植生の配置errordef::植生の配置のコンパイルError;
pub use 画像の復号errordef::画像の復号Error;
#[derive(Debug, thiserror::Error)]
pub enum アセットのコンパイルError {
    #[error("アセット実行時形式への変換に失敗した: {0}")]
    実行時形式変換失敗(#[from] blitz_engine::アセットの実行時形式の読み書きError),
    #[error(transparent)]
    チャンク目録不正(#[from] チャンク目録のコンパイルError),
    #[error("チャンク目録ソースの{行番号}行目が不正である: {内容}")]
    チャンク目録ソース行不正 { 行番号: usize, 内容: String },
    #[error("高さ格子ファイルを読めなかった: {0}")]
    高さ格子ファイルの読み込み失敗(#[from] crate::高さ格子のソース形式::高さ格子ファイルのreadError),
    #[error("地表材質の重み格子の扱いに失敗した: {0}")]
    地表材質の重み格子失敗(#[from] blitz_terrain_bake::地表材質の重み格子エラー),
    #[error("地表材質の重み格子ファイルを読めなかった: {0}")]
    地表材質の重み格子ファイルの読み込み失敗(#[from] crate::地表材質::weights::地表材質の重み格子ファイルのreadError),
    #[error("地形の焼きに失敗した: {0}")]
    地形のベイク失敗(#[from] blitz_terrain_bake::地形のベイクError),
    #[error("glTFの単位の量を作れなかった: {0}")]
    単位の量不正(#[from] blitz_math::単位の量の生成Error), // 植生の群の境界の中心を作る位置の生成も通る
    #[error("インスタンス群の組み立てに失敗した: {0}")]
    インスタンス群失敗(#[from] blitz_engine::インスタンス群の生成Error),
    #[error("寸法を合わせる一様倍率が正の有限値でない: {0}")]
    寸法の一様倍率が正の有限値でない(f32),
    #[error(transparent)]
    不正なglTF(#[from] ソースのglTFのreadError),
    #[error(transparent)]
    植生の配置不正(#[from] 植生の配置のコンパイルError),
    #[error("エディターチャンクソース{パス}が不正である: {原因}")]
    エディターチャンクソース不正 { パス: String, 原因: String },
    #[error("エディター建物配置が不正である: {0}")]
    エディター建物配置不正(String),
    #[error("エディターチャンクの散布が不正である: {0}")]
    エディター散布不正(String),
    #[error("部品で組んだ散布のコンパイルに失敗した: {0}")]
    部品で組んだ散布の失敗(#[from] crate::部品で組む散布::部品で組んだ散布のコンパイルError),
    #[error("組み立てに使う部品の組み上げか照合に失敗した: {0}")]
    組み立てに使う部品の組み上げの失敗(#[from] crate::組み立てに使う部品::組み立てに使う部品の組み上げError),
    #[error(transparent)]
    散布の指定が不正(#[from] 散布のコンパイルError),
    #[error(transparent)]
    テクスチャの格納不正(#[from] テクスチャの格納のコンパイルError),
    #[error("建物の静的物理形状を焼けない: {0}")]
    静的物理形状を焼けない(#[from] crate::建物の静的物理形状::静的物理形状のコンパイルError),
}
