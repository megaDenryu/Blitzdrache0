// 消した要素とは、自分の削除が適用された、位置で指す要素1つのことである。要素は、バリアント・行・カラム・値オブジェクトのどれかであり、どれも List の位置で指す。
// 位置で指す要素を消すと、それより後ろの同じ種類の要素の位置が1つ詰まる。位置で指す下書きの欄が別の要素を指すようになるため、詰まる欄の下書きを見つけるために使う。
export type 消した要素 =
    | { readonly 種類: '行'; readonly シート識別子: string; readonly バリアント位置: number; readonly 行位置: number }
    | { readonly 種類: 'バリアント'; readonly シート識別子: string; readonly バリアント位置: number }
    | { readonly 種類: 'カラム'; readonly シート識別子: string; readonly バリアント位置: number; readonly カラム位置: number }
    | { readonly 種類: '値オブジェクト'; readonly シート識別子: string; readonly 位置: number }

// 同じシートのバリアントを消した結果、指定の位置のバリアントの位置が詰まるか(消した位置以後か)。バリアントの中の要素(行・カラム・タグ)を持つ欄が使う。
export function バリアントの位置が詰まるか(消した: 消した要素, シート識別子: string, バリアント位置: number): boolean {
    return 消した.種類 === 'バリアント' && 消した.シート識別子 === シート識別子 && 消した.バリアント位置 <= バリアント位置
}
