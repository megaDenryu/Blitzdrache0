// 種類の絞り込みの候補とは、種類の絞り込みの選択欄に並べる、木に出てくる種類の見出しの List と、今選んでいる見出し(選んでいなければ null)のことである。
export interface 種類の絞り込みの候補 {
    readonly 見出しList: readonly string[]
    readonly 選んでいる見出し: string | null
}
