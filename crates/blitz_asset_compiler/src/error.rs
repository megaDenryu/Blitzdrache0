//! glTF読込と画像デコードの型付きエラー。
mod scatter;
#[path = "error/チャンク目録.rs"]
mod チャンク目録;
#[path = "error/テクスチャの格納errordef.rs"]
mod テクスチャの格納errordef;
#[path = "error/植生の配置errordef.rs"]
mod 植生の配置errordef;
use blitz_engine::アセットID;
pub use scatter::散布のコンパイルError;
pub(crate) use チャンク目録::チャンク目録のコンパイルError;
pub use テクスチャの格納errordef::テクスチャの格納のコンパイルError;
pub use 植生の配置errordef::植生の配置のコンパイルError;
#[derive(Debug, thiserror::Error)]
pub enum アセットのコンパイルError {
    #[error("カタログに未登録のアセットID: {0}")]
    カタログ未登録(アセットID),
    #[error("ファイル読込に失敗した: {0}")]
    ファイル読込失敗(String),
    #[error("glTFの解析に失敗した: {0}")]
    解析失敗(String),
    #[error("画像デコードに失敗した: {0}")]
    画像デコード失敗(String),
    #[error("glTFにメッシュが無い")]
    メッシュなし,
    #[error("メッシュにプリミティブが無い")]
    プリミティブなし,
    #[error("プリミティブに頂点位置(POSITION)が無い")]
    頂点位置なし,
    #[error("未対応のバッファ形式(data URI等)")]
    未対応バッファ形式,
    #[error("未対応の画像形式(data URI等)")]
    未対応画像形式,
    #[error("スキン付きプリミティブにJOINTS_0またはWEIGHTS_0が無い")]
    スキン頂点属性なし,
    #[error("CUBICSPLINE補間は未対応(判断42のスコープ外)")]
    補間CUBICSPLINE未対応,
    #[error("アセット実行時形式への変換に失敗した: {0}")]
    実行時形式変換失敗(#[from] blitz_engine::アセットの実行時形式の読み書きError),
    #[error(transparent)]
    チャンク目録不正(#[from] チャンク目録のコンパイルError),
    #[error("チャンク目録ソースの{行番号}行目が不正である: {内容}")]
    チャンク目録ソース行不正 { 行番号: usize, 内容: String },
    #[error("高さ格子ファイルを読めなかった: {0}")]
    高さ格子ファイルの読み込み失敗(#[from] crate::高さ格子のソース形式::高さ格子ファイルの読み込みError),
    #[error("地表材質の重み格子の扱いに失敗した: {0}")]
    地表材質の重み格子失敗(#[from] blitz_terrain_bake::地表材質の重み格子エラー),
    #[error("地表材質の重み格子ファイルを読めなかった: {0}")]
    地表材質の重み格子ファイルの読み込み失敗(#[from] crate::地表材質::weights::地表材質の重み格子ファイルの読み込みError),
    #[error("地形の焼きに失敗した: {0}")]
    地形の焼きの失敗(#[from] blitz_terrain_bake::地形の焼きError),
    #[error("インスタンス群の組み立てに失敗した: {0}")]
    インスタンス群失敗(#[from] blitz_engine::インスタンス群の生成Error),
    #[error("glTFの頂点属性を作れなかった: {0}")]
    頂点属性不正(#[from] blitz_engine::メッシュ頂点属性の生成Error),
    #[error("glTFのバインド時姿勢を作れなかった: {0}")]
    バインド時姿勢不正(#[from] blitz_engine::TRSの成分の生成Error),
    #[error("glTFのキーフレームの値を作れなかった: {0}")]
    キーフレームの値不正(blitz_engine::TRSの成分の生成Error),
    #[error("glTFのジョイントを作れなかった: {0}")]
    ジョイント不正(#[from] blitz_engine::ジョイントの生成Error),
    #[error("glTFのアニメーションクリップを作れなかった: {0}")]
    アニメーションクリップ不正(#[from] blitz_engine::アニメーションクリップの生成Error),
    #[error("glTFのアニメーションチャンネルを作れなかった: {0}")]
    アニメーションチャンネル不正(#[from] blitz_engine::チャンネルの生成Error),
    #[error("glTFの単位の量を作れなかった: {0}")]
    単位の量不正(#[from] blitz_math::単位の量の生成Error),
    #[error("材質集合の組み立てに失敗した: {0}")]
    材質集合失敗(#[from] blitz_engine::材質集合の生成Error),
    #[error("プリミティブのマテリアルが材質スロットの語彙に無い")]
    材質スロット未登録, // 語彙は走査から作るため、走査に含めたプリミティブは必ず引ける
    #[error("寸法を合わせる一様倍率が正の有限値でない: {0}")]
    寸法の一様倍率が正の有限値でない(f32),
    #[error(transparent)]
    植生の配置不正(#[from] 植生の配置のコンパイルError),
    #[error("エディターチャンクソース{パス}が不正である: {原因}")]
    エディターチャンクソース不正 { パス: String, 原因: String },
    #[error("エディターチャンクのJSONを直列化できなかった: {0}")]
    エディターチャンクのJSON直列化失敗(String),
    #[error("エディター建物配置が不正である: {0}")]
    エディター建物配置不正(String),
    #[error("エディターチャンクの散布が不正である: {0}")]
    エディター散布不正(String),
    #[error("部品のglTFがメッシュを1つも持たない")]
    部品にメッシュが1つも無い, // 入力契約はメッシュを段の列として読むため段を1つも持てない
    #[error("部品で組んだ散布のコンパイルに失敗した: {0}")]
    部品で組んだ散布の失敗(#[from] crate::部品で組む散布::部品で組んだ散布のコンパイルError),
    #[error("部品で組んだ家の並びのコンパイルに失敗した: {0}")]
    部品で組んだ並びの失敗(#[from] crate::部品で組んだ並び::部品で組んだ並びのコンパイルError),
    #[error(transparent)]
    散布の指定が不正(#[from] 散布のコンパイルError),
    #[error("テクスチャの格納バイト数の算術に失敗した: {0}")]
    テクスチャ格納バイト数の算術失敗(#[from] blitz_engine::テクスチャの格納::テクスチャ格納バイト数の計算Error),
    #[error(transparent)]
    テクスチャの格納不正(#[from] テクスチャの格納のコンパイルError),
    #[error("テクスチャの縮小段の並びが条件を満たさない: {0}")]
    格納済みテクスチャ不正(#[from] blitz_engine::テクスチャの格納::格納済みテクスチャの生成Error),
    #[error("建物の静的物理形状を焼けない: {0}")]
    静的物理形状を焼けない(#[from] crate::建物の静的物理形状::静的物理形状のコンパイルError),
}
