import { 値オブジェクト定義 } from '../値オブジェクト定義.ts'
import { シートを更新する, type 仕様文書 } from '../仕様文書.ts'
import type { I文書コマンド } from './文書コマンド.ts'

export class 値オブジェクトを追加するコマンド implements I文書コマンド {
    constructor(
        readonly シート識別子: string,
    ) {}

    適用する(文書: 仕様文書): 仕様文書 {
        return シートを更新する(文書, this.シート識別子, シート => {
            const 新名前 = `CustomType${シート.値オブジェクト一覧.length + 1}`
            return シート.値オブジェクトを追加する(値オブジェクト定義.作る(新名前, 'string'))
        })
    }
}
