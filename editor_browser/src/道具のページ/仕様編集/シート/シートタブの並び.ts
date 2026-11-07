import { DivC } from 'sengen-ui'
import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import { シートタブ } from './シートタブ.ts'
import { シートタブの並びのクラス } from './style.css.ts'

// シートタブの並びとは、ファイルのシートをタブとして位置の順に横へ並べた部品のことである。映し直すときは、タブの数を末尾で合わせ、中身だけを書き換える。
export class シートタブの並び extends DivC {
    private readonly タブList: シートタブ[] = []

    constructor(private readonly 操作: 仕様編集の操作係) {
        super({ class: シートタブの並びのクラス })
    }

    映す(ファイル: 仕様データの素データ, 選んでいる識別子: string | undefined): void {
        while (this.タブList.length < ファイル.length) {
            const タブ = new シートタブ(this.操作)
            this.タブList.push(タブ)
            this.child(タブ)
        }
        while (this.タブList.length > ファイル.length) this.タブList.pop()?.delete()
        ファイル.forEach((シート, 位置) => this.タブList[位置].映す(シート, シート.id === 選んでいる識別子))
    }
}
