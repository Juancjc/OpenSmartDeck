# OpenSmartDeck — Design do MVP

Data: 2026-12-18

## 1. Objetivo

Plataforma que transforma tablets/celulares Android em telas auxiliares de
monitoramento de um PC Windows, via USB (ADB). Este documento cobre o escopo
do MVP: detecção de dispositivos/emuladores, instalação automática do APK,
comunicação TCP via `adb forward`, coleta de sensores reais do Windows e
exibição em um dashboard fixo no Android. Editor visual, temas, macros e
botões programáveis ficam fora do MVP, mas a arquitetura é preparada para
recebê-los sem reescrever o núcleo (ver seção 9).

## 2. Estrutura do monorepo

```
OpenSmartDeck/
├── desktop/                  Tauri 2 + Vue 3 + TS
│   ├── src/                  UI (components, views, stores, services, types)
│   └── src-tauri/src/
│       ├── adb/              localizar/executar adb, parsing de saída
│       ├── devices/          modelo de dispositivo, registry, seleção
│       ├── sensors/          providers (sysinfo, Windows API, NVML) + hub
│       ├── transport/        servidor TCP-sobre-adb-forward, framing, reconexão
│       ├── protocol/         structs serde do protocolo versionado
│       ├── projects/         abstrações de projeto/página/elemento (contratos futuros)
│       ├── commands/         comandos invocáveis pelo Vue (tauri::command)
│       └── main.rs
├── android/app/               Java puro, Gradle, minSdk 16
├── protocol/
│   ├── schemas/               JSON Schema das mensagens (fonte de verdade)
│   └── examples/              exemplos de payload por tipo de mensagem
├── resources/
│   ├── adb/                   adb vendorizado (fallback se não houver no PATH/SDK)
│   └── apk/                   opensmartdeck.apk (build mais recente, versionado)
├── scripts/                   build/dev helpers (build-apk, run-emulator, etc.)
├── tests/                     testes de integração Rust + relatórios do emulador
└── docs/                      arquitetura, protocolo, limitações conhecidas
```

## 3. Decisões técnicas fixadas

| Item | Decisão | Motivo |
|---|---|---|
| Package Android | `com.opensmartdeck`, Activity única `MainActivity` | simplicidade, sem necessidade de múltiplas activities no MVP |
| minSdkVersion | 16 | requisito explícito |
| targetSdkVersion | 28 | evita exigências recentes (POST_NOTIFICATIONS, foreground service types, cleartext) sem abrir mão de instalar em devices modernos |
| compileSdkVersion | 35 | única versão moderna instalada no ambiente; não afeta o APK final além de disponibilizar APIs mais novas via checks de `Build.VERSION.SDK_INT` |
| Porta TCP | 18765 base, incrementando por dispositivo conectado simultaneamente (18765, 18766, ...) | evita conflito de porta quando múltiplos devices/emuladores estão conectados |
| Framing | NDJSON (1 JSON por linha, `\n`) | simples de implementar em Java puro e Rust, sem overhead de HTTP/WS |
| Toolchain Android | `JAVA_HOME` apontando para o JBR do Android Studio (Java 25) ao invocar Gradle/sdkmanager | Java 8 do sistema é velho demais para AGP/sdkmanager atuais |
| GPU | `nvml-wrapper` para NVIDIA; outros vendors retornam N/A no MVP | há GPU NVIDIA real disponível para validar; AMD/Intel ficam como providers futuros no mesmo trait |
| Empacotamento do APK | compilado manualmente durante o dev, copiado para `resources/apk/opensmartdeck.apk`, embutido como resource estático do Tauri | não recompilar a cada alteração de configuração (requisito explícito) |
| AVD de teste | novo AVD `OpenSmartDeck_Tablet7` (1024x600, imagem android-36 disponível) | não há imagem API 16 distribuível hoje; valida o fluxo principal em resolução de tablet 7" |

## 4. Protocolo (versão 1)

Fonte de verdade em `protocol/schemas/*.json`, espelhada em:
- Rust: `src-tauri/src/protocol/messages.rs` (enum `Message` com `#[serde(tag = "type")]`)
- Java: `android/app/src/main/java/com/opensmartdeck/protocol/Messages.java` (parsing via `org.json`)

Tipos no MVP: `hello`, `config`, `sensors`, `ping`/`pong`. Campos reservados
(não implementados, mas o enum/parser já ignora tipos desconhecidos sem
quebrar): `sync_project`, `sync_asset`, `change_page`, `touch_event`,
`exec_action`, `set_brightness`.

Framing: cada mensagem é um objeto JSON em uma linha, terminada por `\n`.
Tanto o leitor Rust (`tokio::io::BufReader::read_line` sobre um buffer
acumulador) quanto o leitor Java (`BufferedReader.readLine()` sobre o
`InputStream` do socket) tratam mensagens fragmentadas ou concatenadas em uma
única leitura de socket.

Limite de tamanho de mensagem: 64 KB. Mensagens maiores são descartadas e
logadas; o socket não é encerrado por isso (só é encerrado em erro de
I/O ou JSON irrecuperável que quebre o framing).

## 5. Fluxo de dados

```
sysinfo / Windows API / NVML
        │ (poll assíncrono, 1s padrão)
        ▼
sensors::SensorHub  (cada provider retorna Option<T>; nunca inventa valor)
        │ serializa Message::Sensors
        ▼
transport::DeviceConnection (1 por dispositivo)
        │ escreve NDJSON no socket TCP
        ▼
adb forward tcp:PORTA tcp:18765  (túnel USB)
        ▼
Android TcpServerThread (bind 127.0.0.1, único listener)
        │ parse NDJSON em thread de rede dedicada
        ▼
fila (Handler/Looper) → DashboardView.invalidate() na UI thread
```

Comandos do usuário (selecionar device, instalar APK, trocar orientação,
iniciar/parar monitoramento, reconectar) seguem o caminho inverso: Vue
(`invoke`) → `commands::*` → `adb`/`devices`/`transport` → eventos Tauri
(`emit`) atualizam UI e diagnóstico.

## 6. Gerenciamento de dispositivos e ADB

Resolução do binário `adb`, em ordem: PATH → `%ANDROID_HOME%/platform-tools`
→ `resources/adb/` vendorizado. Todos os comandos dirigidos a um dispositivo
usam `-s SERIAL` explicitamente — nunca dependem do "dispositivo default".

Coleta de informação do device com fallback em cascata:
1. `getprop` (modelo, fabricante, versão Android, API level, ABI)
2. `wm size` / `wm density` (pode não existir/funcionar em API 16)
3. Payload `hello` enviado pelo próprio APK após conectar — **fonte de
   verdade final** para resolução/densidade/orientação, já que a API nativa
   Android (`DisplayMetrics`) sempre funciona mesmo quando o comando `wm`
   não está disponível ou retorna formato inesperado.

Estados de dispositivo expostos à UI: `device` (autorizado, pronto),
`unauthorized`, `offline`, `emulator` (flag adicional, não um estado
exclusivo).

## 7. Instalação do APK

1. `adb -s SERIAL shell pm path com.opensmartdeck` (ou `dumpsys package`) para
   checar se já está instalado e qual `versionCode`.
2. Comparar com o `versionCode` do APK embutido (lido do próprio arquivo via
   `aapt dump badging` se disponível, ou de um arquivo de manifesto de
   versão gerado no build).
3. Instalar somente se ausente ou desatualizado: `adb -s SERIAL install -r
   resources/apk/opensmartdeck.apk` (o `-r` preserva dados em atualização,
   mesma assinatura/package em todo build).
4. Tratar explicitamente `INSTALL_FAILED_OLDER_SDK` (incompatibilidade de
   API) e demais falhas conhecidas de `adb install`, reportando mensagem
   específica na UI — nunca um erro genérico.
5. Progresso exposto via eventos Tauri (`installing`, `progress`,
   `done`/`error`) consumidos pela tela de configuração.
6. Após instalar: `adb -s SERIAL shell am start -n
   com.opensmartdeck/.MainActivity`.

## 8. Reconexão e resiliência

- Heartbeat `ping`/`pong` a cada N segundos (configurável, padrão 5s); 2
  ciclos perdidos ⇒ conexão considerada morta.
- Ao detectar queda (erro de I/O ou heartbeat perdido): refazer `adb
  forward` (idempotente) e tentar reconectar com backoff exponencial (1s,
  2s, 5s, cap 10s), sem bloquear a UI (tudo em tasks Tokio).
- Lado Android: se o socket cair, a `TcpServerThread` volta a aceitar
  conexões (não derruba a Activity); um indicador visual de "desconectado"
  aparece no dashboard enquanto não há conexão ativa.
- Nenhuma operação de rede/ADB roda na UI thread em nenhum dos dois lados.

## 9. Pontos de extensão (preparação para o futuro, sem implementar agora)

Contratos criados em `src-tauri/src/projects/` (Rust) e espelhados
conceitualmente no formato de arquivo `.deck`:

- `Project`, `Page`, `Element` (tipo + posição + fonte de dados), `DataSource`,
  `ImageAsset`, `TouchZone`, `DeviceConfig`, `Renderer` (trait), `Transport`
  (trait já existe de fato, pois `transport` precisa ser abstraído de
  qualquer forma para suportar múltiplos dispositivos).
- O dashboard fixo do MVP é modelado internamente como um `Project` de uma
  página só com elementos fixos — não como um caso especial — para que o
  futuro editor reaproveite a mesma estrutura sem migração de dados.
- Formato de projeto em disco (não lido/escrito pelo MVP, apenas a pasta e o
  `manifest.json` mínimo existem como placeholder documentado):
  `project.deck/manifest.json`, `pages/home.json`, `assets/{backgrounds,icons,fonts}/`.

## 10. Testes e critério de "funciona de verdade"

- Unitários (Rust): framing NDJSON (fragmentado/concatenado/múltiplas msgs
  numa leitura), parsing de `adb devices -l` e `getprop`, lógica de decisão
  instalar-vs-atualizar.
- Integração: os 14 cenários da seção 13 do pedido original, executados
  contra o AVD `OpenSmartDeck_Tablet7` criado para este projeto — screenshots
  do emulador e logs de comunicação como evidência, nunca "compilou logo
  funciona".
- Limitação conhecida documentada explicitamente: Android API 16 real
  (física ou emulada) não pôde ser testada neste ambiente; a compatibilidade
  de código é mantida via `Build.VERSION.SDK_INT` guards e ausência de APIs
  >16 sem fallback, mas não há prova empírica em API 16.

## 11. Segurança

- `ServerSocket` Android faz bind em `127.0.0.1` (loopback) — nunca em
  `0.0.0.0`; só acessível via `adb forward`, não pela rede.
- Nenhum tipo de mensagem no MVP executa comandos arbitrários vindos do
  tablet (`exec_action` é só placeholder reservado no enum, sem handler).
- Toda mensagem recebida é validada contra o schema antes de ser processada;
  mensagens inválidas são logadas e descartadas, não derrubam a conexão.

## 12. Fora de escopo (explícito)

Editor visual drag-and-drop, temas/skins customizáveis, macros, botões
programáveis, sincronização de projeto/assets, `TOUCH_EVENT`/`EXEC_ACTION`
reais. Os contratos para isso existem (seção 9); a implementação, não.
