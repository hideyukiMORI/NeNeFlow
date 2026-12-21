# #128　外部BPMNの標準文書属性を保持する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/128)・[ADR 0055](../adr/0055-document-attributes.md)

ED-014、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 対応

#127 の efdbeff を取り込み開始時 CPU 17%。未完了 Issue を照合し、書込不可の GitHub 連携に代わり許可済みの課題を gh issue create で登録。ADR 0031 とローカルの BPMN20.xsd を照合。flow_domain の Definitions と Process、flow_edit の再採番、flow_storage の XML 境界・出力と[試料](../../crates/flow_storage/fixtures/attributed-shipping.bpmn)を変更。既存属性照合や権限判定を緩めず5項目を復元する。図の補助 ID は従来通り再生成し targetNamespace は Flow の値に変換する。入力にある出力元はそのまま保持し、履歴や真正性の証拠には使わない。製品の依存、スキーマ変更なし。

## 検証

- 低優先度、オフライン、1ジョブで cargo fmt と cargo check --locked -p flow_storage -p flow_edit 成功。cargo test --locked -p flow_edit -p flow_storage --lib -- document_attributes external_bpmn_is_only unsupported_external external_inspection v1_fixture explicit_links message_round_trip subprocess_nested のうち初回10件成功、正常例の文書 ID と既存の出荷工程が同じ Task_3 だったため3件が25行目の DuplicateId。文書 ID を Definitions_1 に修正し、重複の拒否試験は独立。対象3件が成功、通算13件。空文字、省略、特殊文字、別名保存、再読込、採番、未知属性や実行モデル保護、旧形式を検証。cargo clippy --locked -p flow_domain -p flow_edit -p flow_storage --no-deps --tests -- -D warnings、python -B eng/conformance.py（負例32）、cargo build --locked -p flow_app --bin flow_app 成功。
- Windows 125%の専用試験プロセス、UI Automation とキー相当メッセージ。外部図の7工程・7経路を開き Gateway_1 を「同時に確認」に改名、出荷手続.bpmn に別名保存。元のハッシュ不変、改名と targetNamespace 以外の全文一致、両方が [BPMN20.xsd](parallel-123.md#xml-schema-との照合) 適合。物理キー・Narrator は未検証。

## 外部アプリとの交換境界

- [bpmn-moddle](https://github.com/bpmn-io/bpmn-moddle) の使用例を照合。Web から simple.bpmn と rollup.config.js は取得不能。サンドボックス側に npm なし。既存の所有者環境の Node.js と npm で、D 側だけに npm install --ignore-scripts --no-fund --no-audit --save-exact bpmn-moddle@10.0.0。min-dash 5.1.0、moddle 8.2.1、moddle-xml 12.3.2、saxen 11.2.0。インストールスクリプト無効。試験中は node --permission で試験領域だけに読み書きを限定。
- attributes は上記別名保存版、messages は #126 試料、subprocess と folded は #127 試料の開閉2状態。下の検査で外部読込・書出・再読込とも警告0件。再出力の ID 数は順に32、28、27、27。各 XML は .NET XmlSchemaSet 検証成功。ビルド済み flow_storage にリンクした rustc の検査で DocumentFile::open が4件とも Import、元との Process 全項目の一致を確認。特定のデスクトップ製品の画面互換は未確認。

```js
import {BpmnModdle} from 'bpmn-moddle';
import fs from 'node:fs';
import assert from 'node:assert/strict';
for (const name of ['attributes','messages','subprocess','folded']) {
 const moddle = new BpmnModdle();
 const source = fs.readFileSync(name+'.bpmn','utf8');
 const { rootElement: doc,warnings, elementsById: ids }=await moddle.fromXML(source);
 assert.deepEqual(warnings,[]);
 const process=doc.rootElements.find(e=>e.$type==='bpmn:Process');
 console.log(name,doc.id,process.name,doc.exporter,doc.exporterVersion,process.flowElements.length);
 if(name==='attributes'){
   assert.equal(doc.name,'倉庫 & 配送');
   assert.equal(doc.exporter,'Example Modeler');
   assert.equal(ids.Gateway_1.name,'同時に確認');
   assert.deepEqual(ids.Gateway_1.outgoing.map(x=>x.id),['Flow_3','Flow_2']);
 }
 if(name==='messages'){
   assert.equal(ids.Flow_1.sourceRef,ids.Pool_1);
   assert.equal(ids.Flow_4.targetRef,ids.Pool_2);
   assert.equal(ids.FlowDI_Local.processRef,process);
   assert.equal(ids.FlowDI_Collaboration.messageFlows.length,2);
 }
 if(name==='subprocess'||name==='folded'){
   assert.equal(ids.SubProcess_1.flowElements.length,7);
   assert.equal(ids.Task_2.$parent,ids.SubProcess_1);
   assert.equal(ids.FlowDI_S_SubProcess_1.isExpanded,name==='subprocess');
 }
 const {xml}=await moddle.toXML(doc,{format:true});
 fs.writeFileSync('external-'+name+'.bpmn',xml);
 const re=await moddle.fromXML(xml);
 assert.deepEqual(re.warnings,[]);
 console.log('OK',name,Object.keys(ids).length,'IDs',Buffer.byteLength(xml),'bytes');
}
```

```rust
use std::path::Path;
use flow_storage::DocumentFile;
fn main(){
    for name in ["attributes","messages","subprocess","folded"]{
        let orig=DocumentFile::open(Path::new(&format!("{name}.bpmn"))).expect("open");
        match DocumentFile::open(Path::new(&format!("external-{name}.bpmn"))){
            Ok(doc)=>println!("{} {:?} model equals: {}",name,doc.access(),doc.process()==orig.process()),
            Err(e)=>println!("{} {:?}",name,e)
        }
    }
}
```

- [bpmn-js の公開例](https://github.com/bpmn-io/bpmn-js-examples/blob/main/starter/diagram.bpmn)もコピーで確認。SHA-256 985C2C317AF60A00B83D62FD218B63E2949B293D612B32C50937CD1304F1ABA2。6工程6経路が ReadOnly(Diagram)。独自の参加者構成、ラベルの位置と様式、空の targetNamespace、schemaLocation 等があり、保持を確認できないため別名保存を許していない。元 XML は収載しない。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/128-attributes に保持し、統合・必要反映後に整理する。
