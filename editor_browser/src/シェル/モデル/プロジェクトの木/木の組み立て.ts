import type { エクスプローラーのファイルの項目, プロジェクトフォルダーからの相対パスの表記 } from '../../../生成/Webの契約.ts'
import type { 木のファイル, 木のフォルダー, 木のフォルダーの中身 } from './木の項目.ts'
import { 位置の名前の部分, 親の位置の表記 } from './位置の表記.ts'

interface 作りかけの中身 {
    readonly フォルダーList: 作りかけのフォルダー[]
    readonly ファイルList: 木のファイル[]
}

interface 作りかけのフォルダー extends 作りかけの中身 {
    readonly 位置: プロジェクトフォルダーからの相対パスの表記
    readonly 名前: string
}

// 組み上がった木とは、並べ終えた直下と、位置からフォルダーとファイルを引く表のことである。
export interface 組み上がった木 {
    readonly 直下: 木のフォルダーの中身
    readonly フォルダーMap: ReadonlyMap<プロジェクトフォルダーからの相対パスの表記, 木のフォルダー>
    readonly ファイルMap: ReadonlyMap<プロジェクトフォルダーからの相対パスの表記, 木のファイル>
}

const 名前の順 = new Intl.Collator('ja', { numeric: true })

// 木の組み立てとは、フォルダーの位置の列とファイルの項目の列から、フォルダーの入れ子を作る処理のことである。作る途中のフォルダーの表(位置から引く)を持つ。
// 親のフォルダーが列に無くても、位置から祖先を作り、同じ位置のフォルダーは1つだけ作る。各フォルダーの中は、フォルダーを先・ファイルを後に、名前の順(数字は数として比べる)に並べる。
export class 木の組み立て {
    private readonly 直下: 作りかけの中身 = { フォルダーList: [], ファイルList: [] }
    private readonly フォルダーMap = new Map<プロジェクトフォルダーからの相対パスの表記, 作りかけのフォルダー>()
    private readonly ファイルMap = new Map<プロジェクトフォルダーからの相対パスの表記, 木のファイル>()

    フォルダーを足す(位置: プロジェクトフォルダーからの相対パスの表記): void {
        this.フォルダーを取る(位置)
    }

    ファイルを足す(位置: プロジェクトフォルダーからの相対パスの表記, 項目: エクスプローラーのファイルの項目): void {
        const ファイル: 木のファイル = { 位置, 名前: 位置の名前の部分(位置), 項目 }
        this.ファイルMap.set(位置, ファイル)
        this.親を取る(位置).ファイルList.push(ファイル)
    }

    並べて組み上げる(): 組み上がった木 {
        this.中を並べる(this.直下)
        this.フォルダーMap.forEach((フォルダー) => this.中を並べる(フォルダー))
        return { 直下: this.直下, フォルダーMap: this.フォルダーMap, ファイルMap: this.ファイルMap }
    }

    private フォルダーを取る(位置: プロジェクトフォルダーからの相対パスの表記): 作りかけのフォルダー {
        const 既存 = this.フォルダーMap.get(位置)
        if (既存 !== undefined) return 既存
        const フォルダー: 作りかけのフォルダー = { 位置, 名前: 位置の名前の部分(位置), フォルダーList: [], ファイルList: [] }
        this.フォルダーMap.set(位置, フォルダー)
        this.親を取る(位置).フォルダーList.push(フォルダー)
        return フォルダー
    }

    private 親を取る(位置: プロジェクトフォルダーからの相対パスの表記): 作りかけの中身 {
        const 親の位置 = 親の位置の表記(位置)
        return 親の位置 === null ? this.直下 : this.フォルダーを取る(親の位置)
    }

    private 中を並べる(中身: 作りかけの中身): void {
        中身.フォルダーList.sort((左, 右) => 名前の順.compare(左.名前, 右.名前))
        中身.ファイルList.sort((左, 右) => 名前の順.compare(左.名前, 右.名前))
    }
}
