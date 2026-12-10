import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'

// 話者の候補とは、話者の欄へ選んで入れられる名前のことである。この人物の名前と、つながりの相手の今の名前を、重ねずに並べる。
// 相手の今の名前が無い(人物の一覧に居ない)ときと、空白だけのときは、候補に入れない。
export function 話者の候補を集める(素データ: 人物定義の表示用の素データ): string[] {
    const 名前List = [素データ.見出し.名前, ...素データ.つながりlist.map((相手) => 相手.今の名前)]
    const 候補List: string[] = []
    for (const 名前 of 名前List) {
        if (名前 !== null && 名前.trim() !== '' && !候補List.includes(名前)) 候補List.push(名前)
    }
    return 候補List
}
