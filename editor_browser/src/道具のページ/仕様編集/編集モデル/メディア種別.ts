// メディア種別とは、セルの値をURLとして扱い拡大表示できるカラム型の区別のことである。
// 組み込みカラム型の部分集合であり、モーダル表示の対象を決める。

export type メディア種別 = 'image' | 'video' | 'audio'

export function メディア種別か(値: string): 値 is メディア種別 {
    return 値 === 'image' || 値 === 'video' || 値 === 'audio'
}

export function メディア種別の表示名(種別: メディア種別): string {
    switch (種別) {
        case 'image':
            return '画像'
        case 'video':
            return '動画'
        case 'audio':
            return '音声'
    }
}
