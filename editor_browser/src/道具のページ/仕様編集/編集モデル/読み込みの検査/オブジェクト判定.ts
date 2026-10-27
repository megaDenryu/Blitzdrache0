// 外部境界（取り込んだJSON）をunknownで受け取り、即座に絞り込むための共通判定。

export function オブジェクトか(値: unknown): 値 is Record<string, unknown> {
    return typeof 値 === 'object' && 値 !== null
}
