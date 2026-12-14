import { SelectC } from 'sengen-ui'
import { 入力欄のクラス } from '../../../シェル/道具のページの契約/index.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import { 値オブジェクト基底型か } from '../編集モデル/値オブジェクト定義.ts'

const 基底型の選択肢 = [
    { value: 'string', text: 'string (文字列)' },
    { value: 'number', text: 'number (数値)' },
    { value: 'boolean', text: 'boolean (真偽値)' },
    { value: 'enum', text: 'enum (列挙型)' },
] as const

// 基底型の選択欄とは、値オブジェクト1つの基底型を選ぶ選択欄のことである。選んだ時点で、基底型を変える操作を1つ渡す(文字の欄でないため、下書きは持たない)。
// 渡した操作が適用されなかったときは、次の映し直しで、最後に映したファイルの基底型へ戻る。
export class 基底型の選択欄 extends SelectC {
    private 変更先: { readonly シート識別子: string; readonly 位置: number } | undefined

    constructor(操作: 仕様編集の操作係) {
        super({ class: 入力欄のクラス, options: 基底型の選択肢.map((選択肢) => ({ value: 選択肢.value, text: 選択肢.text })) })
        this.onSelectChange(() => {
            const 選んだ型 = this.getValue()
            if (this.変更先 !== undefined && 値オブジェクト基底型か(選んだ型)) 操作.定義.値オブジェクトの基底型を変える(this.変更先.シート識別子, this.変更先.位置, 選んだ型)
        })
    }

    映す(シート識別子: string, 位置: number, 基底型: string): void {
        this.変更先 = { シート識別子, 位置 }
        if (this.getValue() !== 基底型) this.setValue(基底型)
    }
}
