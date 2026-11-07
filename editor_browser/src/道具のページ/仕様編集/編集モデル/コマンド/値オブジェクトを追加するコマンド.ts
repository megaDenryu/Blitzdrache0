import { 値オブジェクト定義 } from '../値オブジェクト定義.ts'
import { シートを更新する, type 仕様ファイル } from '../仕様ファイル.ts'
import type { Iファイルコマンド } from './ファイルコマンド.ts'

export class 値オブジェクトを追加するコマンド implements Iファイルコマンド {
    constructor(
        readonly シート識別子: string,
    ) {}

    適用する(ファイル: 仕様ファイル): 仕様ファイル {
        return シートを更新する(ファイル, this.シート識別子, シート => {
            const 新名前 = `CustomType${シート.値オブジェクト一覧.length + 1}`
            return シート.値オブジェクトを追加する(値オブジェクト定義.作る(新名前, 'string'))
        })
    }
}
