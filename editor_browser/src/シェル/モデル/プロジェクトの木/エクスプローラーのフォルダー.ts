import type { エクスプローラーのファイル } from './エクスプローラーのファイル.ts'
import type { 木の位置 } from './木の位置.ts'

const 名前の順 = new Intl.Collator('ja', { numeric: true })

// エクスプローラーのフォルダーの中身とは、フォルダー(プロジェクトの直下を含む)のすぐ下にある、フォルダーとファイルのことである。
// 木を組むときだけ足し、組み終えたら名前の順に並べる(フォルダーを先・ファイルを後に出すのは、中身を読む側が決める)。
// エクスプローラーのフォルダーは中身を持ち、中身はフォルダーを持つ入れ子であり、互いを型で読み合うため、1つのファイルに置く。
export class エクスプローラーのフォルダーの中身 {
    private readonly 中のフォルダーList: エクスプローラーのフォルダー[] = []
    private readonly 中のファイルList: エクスプローラーのファイル[] = []

    フォルダーList(): readonly エクスプローラーのフォルダー[] {
        return this.中のフォルダーList
    }

    ファイルList(): readonly エクスプローラーのファイル[] {
        return this.中のファイルList
    }

    フォルダーを足す(フォルダー: エクスプローラーのフォルダー): void {
        this.中のフォルダーList.push(フォルダー)
    }

    ファイルを足す(ファイル: エクスプローラーのファイル): void {
        this.中のファイルList.push(ファイル)
    }

    名前の順に並べる(): void {
        this.中のフォルダーList.sort((左, 右) => 名前の順.compare(左.名前(), 右.名前()))
        this.中のファイルList.sort((左, 右) => 名前の順.compare(左.名前(), 右.名前()))
    }
}

// エクスプローラーのフォルダーとは、プロジェクトの直下でないフォルダー1つのことである。
export class エクスプローラーのフォルダー {
    readonly 中身 = new エクスプローラーのフォルダーの中身()

    constructor(readonly 位置: 木の位置) {}

    名前(): string {
        return this.位置.名前()
    }
}
