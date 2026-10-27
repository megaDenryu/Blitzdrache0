// 生成コードは「見出しコメント＋本体」の節を空行で連ねた形をしている。
// 本体が空の節は落とす。空の見出しだけが並ぶ出力を作らないためである。

export interface 出力の節 {
    readonly 見出し: string | undefined
    readonly 本体: string
}

export function 節を連ねる(節一覧: readonly 出力の節[], 見出し記号 = '//'): string {
    return 節一覧
        .filter(節 => 節.本体.trim().length > 0)
        .map(節 => (節.見出し ? `${見出し記号} --- ${節.見出し} ---\n${節.本体}` : 節.本体))
        .join('\n\n')
}
