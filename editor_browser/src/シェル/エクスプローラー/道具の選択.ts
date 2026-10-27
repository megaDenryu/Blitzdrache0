import { SelectC } from 'sengen-ui'
import type { 拡張子の表記, 道具の種類の名前 } from '../../生成/Webの契約.ts'
import { 入力欄のクラス } from '../道具のページの契約/index.ts'

export interface 新しく作れる道具 {
    readonly 道具の種類: 道具の種類の名前
    readonly 拡張子: 拡張子の表記
}

// 道具の選択とは、新しく作る編集ファイルの道具の種類を選ぶ選択欄のことである。候補を入れ替えても、選んでいた道具が残っていれば選んだままにする。
export class 道具の選択 extends SelectC {
    private 候補List: readonly 新しく作れる道具[] = []

    constructor() {
        super({ class: 入力欄のクラス })
    }

    候補を映す(候補List: readonly 新しく作れる道具[]): void {
        const 選んでいた名前 = this.getValue()
        this.候補List = 候補List
        this.setOptions(候補List.map((候補) => ({ value: 候補.道具の種類, text: 候補.道具の種類, selected: 候補.道具の種類 === 選んでいた名前 })))
    }

    選んでいる道具(): 新しく作れる道具 | null {
        const 名前 = this.getValue()
        return this.候補List.find((候補) => 候補.道具の種類 === 名前) ?? null
    }
}
