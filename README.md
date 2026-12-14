# NF-e Lens

[![CI](https://github.com/SAMUKANINJA/nfe-validator-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/SAMUKANINJA/nfe-validator-rust/actions/workflows/ci.yml)
[![Release installers](https://github.com/SAMUKANINJA/nfe-validator-rust/actions/workflows/release.yml/badge.svg)](https://github.com/SAMUKANINJA/nfe-validator-rust/actions/workflows/release.yml)
![Rust](https://img.shields.io/badge/Rust-2021-orange) ![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB) ![React](https://img.shields.io/badge/React-19-61DAFB) ![License](https://img.shields.io/badge/license-MIT-green)

**🇺🇸 [English](#english) · 🇧🇷 [Português](#português) · 🇪🇸 [Español](#español)**

![NF-e Lens checking an invoice with wrong totals](docs/screenshot-en.png)

---

## English

Desktop app that checks Brazilian electronic invoices (**NF-e**, model 55, and **NFC-e**, model 65) **entirely on your computer**. Open or drop an XML file and it tells you, in English, Portuguese or Spanish, what is right and what is wrong.

### What it checks

| Area | Checks |
|---|---|
| File | Well-formed XML, that it really is an NF-e, test environment (homologação) warning |
| Access key | 44 characters, mod-11 check digit, and that state, year/month, CNPJ, model, series, number and emission type in the key match the XML; authorization protocol refers to the same key |
| Issuer and recipient | CNPJ and CPF check digits, including the new **alphanumeric CNPJ** (2026 rule); recipient required on NF-e, optional on NFC-e |
| Items | Quantity × unit price = line total, for every line |
| Totals | Sums of products, discounts, freight, insurance, other costs and ICMS against `ICMSTot`, and the invoice total formula (`vNF`) |
| Payment | Payments minus change against the invoice total |

All money is handled with exact decimals (`rust_decimal`), never floating point, with the one-cent tolerance the tax authority uses.

### Download the installer

Get the latest version from **[Releases](https://github.com/SAMUKANINJA/nfe-validator-rust/releases/latest)**:

| System | File |
|---|---|
| Windows 10/11 | `NF-e.Lens_x.y.z_x64-setup.exe` or `.msi` |
| macOS (Apple Silicon) | `NF-e.Lens_x.y.z_aarch64.dmg` |
| macOS (Intel) | `NF-e.Lens_x.y.z_x64.dmg` |
| Linux | `.AppImage`, `.deb` or `.rpm` |

The installers are built by GitHub Actions from this code and are **not code-signed** (a certificate costs money), so the system warns you the first time:

- **Windows:** on "Windows protected your PC", click **More info → Run anyway**.
- **macOS:** open it once with **right-click → Open**, or go to **System Settings → Privacy & Security → Open Anyway**. If macOS says the app "is damaged", run `xattr -dr com.apple.quarantine "/Applications/NF-e Lens.app"`.
- **Linux:** for the AppImage, `chmod +x` the file and run it.

Then click one of the **fictitious samples** to see it working without your own files.

### Run from source

Requirements: [Rust](https://rustup.rs) (stable), Node.js 20+, and on Linux the webview libraries (`libwebkit2gtk-4.1-dev librsvg2-dev`).

```bash
git clone https://github.com/SAMUKANINJA/nfe-validator-rust.git
cd nfe-validator-rust
npm ci
npm run tauri dev        # opens the app with hot reload
npm run tauri build      # builds an installer for your system
cargo test --workspace   # runs the tests (needs `npm run build` once first)
```

### Architecture

```mermaid
flowchart LR
  UI["React + TypeScript<br/>(file picker, drag and drop, EN/PT/ES)"] -- "invoke('validate_xml', text)" --> CMD["Tauri command<br/>src-tauri"]
  CMD --> CORE["nfe-core (pure Rust library)"]
  CORE --> XML["Safe XML reader<br/>quick-xml, no DOCTYPE, size and depth limits"]
  CORE --> KEY["Access key parser<br/>mod-11"]
  CORE --> DOC["CNPJ / CPF<br/>numeric and alphanumeric"]
  CORE --> TOT["Items, totals, payment<br/>exact decimals"]
  CORE -- "Report { valid, summary, checks[code, params] }" --> UI
```

- **`crates/nfe-core`** has all the rules and no I/O. It returns stable codes such as `totals.invoice_total` with raw values, and the interface turns them into sentences in each language. The same library could power a CLI, a server or WebAssembly.
- **`src-tauri`** exposes one command, `validate_xml`, which runs off the main thread.
- **`src`** is the React interface. The samples are bundled with the app.

### Security

- **No network, no file system, no shell.** The app installs no Tauri plugins and its capability file grants only `core:default`. The file is read in the page and only its text reaches Rust.
- **Content Security Policy** allows only the app's own scripts; the prototype is frozen.
- **XXE-safe parsing:** any `DOCTYPE` or entity is refused, input is capped at 5 MB, 64 levels and 200,000 elements, so a hostile file cannot read local files or exhaust memory.
- Tests feed it malformed XML, an XXE payload, HTML and an oversized file and check that it fails cleanly.
- CI runs `cargo audit` and `npm audit` on every push.

### Tests

`cargo test --workspace` runs unit tests for check digits, key parsing and the XML reader, integration tests over the five sample invoices, and a test of the Tauri command. CI also runs `rustfmt`, `clippy -D warnings` and the TypeScript type check.

The samples in [`samples/`](samples) are **fictitious** and generated by [`scripts/make_samples.py`](scripts/make_samples.py). The CNPJs are public test numbers, including the Federal Revenue's example alphanumeric CNPJ.

### About this project

Built by Samuel Vieira with AI assistance, as a portfolio project. It checks structure and arithmetic only: it does not verify the digital signature, the XSD schema or the invoice status at SEFAZ.

---

## Português

App de desktop que confere notas fiscais eletrônicas (**NF-e**, modelo 55, e **NFC-e**, modelo 65) **inteiramente no seu computador**. Abra ou solte um XML e ele mostra, em português, inglês ou espanhol, o que está certo e o que está errado.

![NF-e Lens conferindo uma NF-e válida](docs/screenshot-pt.png)

### O que ele confere

| Área | Verificações |
|---|---|
| Arquivo | XML bem formado, se é mesmo uma NF-e, aviso de ambiente de homologação |
| Chave de acesso | 44 caracteres, dígito verificador (módulo 11), e se UF, ano/mês, CNPJ, modelo, série, número e tipo de emissão da chave batem com o XML; protocolo de autorização da mesma chave |
| Emitente e destinatário | Dígitos do CNPJ e do CPF, inclusive o novo **CNPJ alfanumérico** (regra de 2026); destinatário obrigatório na NF-e e opcional na NFC-e |
| Itens | Quantidade × valor unitário = valor da linha, em todas as linhas |
| Totais | Soma de produtos, descontos, frete, seguro, outras despesas e ICMS contra o `ICMSTot`, e a fórmula do total da nota (`vNF`) |
| Pagamento | Pagamentos menos troco contra o total da nota |

Todos os valores usam decimais exatos (`rust_decimal`), nunca ponto flutuante, com a tolerância de um centavo usada pela SEFAZ.

### Baixar o instalador

Pegue a versão mais nova em **[Releases](https://github.com/SAMUKANINJA/nfe-validator-rust/releases/latest)**:

| Sistema | Arquivo |
|---|---|
| Windows 10/11 | `NF-e.Lens_x.y.z_x64-setup.exe` ou `.msi` |
| macOS (Apple Silicon) | `NF-e.Lens_x.y.z_aarch64.dmg` |
| macOS (Intel) | `NF-e.Lens_x.y.z_x64.dmg` |
| Linux | `.AppImage`, `.deb` ou `.rpm` |

Os instaladores são gerados pelo GitHub Actions a partir deste código e **não têm assinatura digital** (o certificado é pago), então o sistema avisa na primeira vez:

- **Windows:** em "O Windows protegeu o computador", clique em **Mais informações → Executar assim mesmo**.
- **macOS:** abra uma vez com **botão direito → Abrir**, ou vá em **Ajustes do Sistema → Privacidade e Segurança → Abrir Mesmo Assim**. Se o macOS disser que o app "está danificado", rode `xattr -dr com.apple.quarantine "/Applications/NF-e Lens.app"`.
- **Linux:** no AppImage, dê `chmod +x` no arquivo e execute.

Depois clique em um dos **exemplos fictícios** para ver funcionando sem usar arquivos seus.

### Rodar pelo código-fonte

Requisitos: [Rust](https://rustup.rs) (stable), Node.js 20+ e, no Linux, as bibliotecas do webview (`libwebkit2gtk-4.1-dev librsvg2-dev`).

```bash
git clone https://github.com/SAMUKANINJA/nfe-validator-rust.git
cd nfe-validator-rust
npm ci
npm run tauri dev        # abre o app com recarga automática
npm run tauri build      # gera o instalador do seu sistema
cargo test --workspace   # roda os testes (rode `npm run build` uma vez antes)
```

### Arquitetura

O diagrama está na seção em inglês.

- **`crates/nfe-core`** tem todas as regras e nenhum acesso a disco ou rede. Devolve códigos estáveis como `totals.invoice_total` com os valores, e a interface transforma em frases em cada idioma. A mesma biblioteca serviria para uma CLI, um servidor ou WebAssembly.
- **`src-tauri`** expõe um único comando, `validate_xml`, que roda fora da thread principal.
- **`src`** é a interface em React. Os exemplos vão embutidos no app.

### Segurança

- **Sem rede, sem sistema de arquivos, sem shell.** O app não instala plugins do Tauri e o arquivo de capabilities libera só `core:default`. O arquivo é lido na própria página e só o texto chega ao Rust.
- **Content Security Policy** permite apenas os scripts do próprio app; o prototype é congelado.
- **Leitura de XML protegida contra XXE:** qualquer `DOCTYPE` ou entidade é recusado e a entrada é limitada a 5 MB, 64 níveis e 200 mil elementos, então um arquivo malicioso não lê arquivos locais nem esgota a memória.
- Os testes enviam XML malformado, um ataque XXE, HTML e um arquivo grande demais e conferem que tudo falha de forma limpa.
- O CI roda `cargo audit` e `npm audit` a cada push.

### Testes

`cargo test --workspace` roda testes unitários de dígitos verificadores, da chave e do leitor de XML, testes de integração com as cinco notas de exemplo e um teste do comando do Tauri. O CI também roda `rustfmt`, `clippy -D warnings` e a checagem de tipos do TypeScript.

As notas em [`samples/`](samples) são **fictícias** e geradas por [`scripts/make_samples.py`](scripts/make_samples.py). Os CNPJs são números públicos de teste, inclusive o CNPJ alfanumérico de exemplo da Receita Federal.

### Sobre o projeto

Feito por Samuel Vieira com assistência de IA, como projeto de portfólio. Confere estrutura e contas: não valida a assinatura digital, o schema XSD nem a situação da nota na SEFAZ.

---

## Español

App de escritorio que revisa facturas electrónicas brasileñas (**NF-e**, modelo 55, y **NFC-e**, modelo 65) **completamente en tu computadora**. Abre o suelta un XML y te muestra, en español, portugués o inglés, qué está bien y qué está mal.

### Qué revisa

| Área | Verificaciones |
|---|---|
| Archivo | XML bien formado, que realmente sea una NF-e, aviso de ambiente de prueba (homologação) |
| Clave de acceso | 44 caracteres, dígito verificador (módulo 11), y que estado, año/mes, CNPJ, modelo, serie, número y tipo de emisión de la clave coincidan con el XML; protocolo de autorización de la misma clave |
| Emisor y destinatario | Dígitos del CNPJ y del CPF, incluido el nuevo **CNPJ alfanumérico** (regla de 2026); destinatario obligatorio en NF-e y opcional en NFC-e |
| Ítems | Cantidad × precio unitario = total de la línea, en todas las líneas |
| Totales | Suma de productos, descuentos, flete, seguro, otros gastos e ICMS contra `ICMSTot`, y la fórmula del total (`vNF`) |
| Pago | Pagos menos cambio contra el total de la factura |

Todos los montos usan decimales exactos (`rust_decimal`), nunca punto flotante, con la tolerancia de un centavo que usa la autoridad fiscal.

### Descargar el instalador

Descarga la última versión en **[Releases](https://github.com/SAMUKANINJA/nfe-validator-rust/releases/latest)**:

| Sistema | Archivo |
|---|---|
| Windows 10/11 | `NF-e.Lens_x.y.z_x64-setup.exe` o `.msi` |
| macOS (Apple Silicon) | `NF-e.Lens_x.y.z_aarch64.dmg` |
| macOS (Intel) | `NF-e.Lens_x.y.z_x64.dmg` |
| Linux | `.AppImage`, `.deb` o `.rpm` |

Los instaladores los genera GitHub Actions a partir de este código y **no están firmados** (el certificado es de pago), así que el sistema avisa la primera vez:

- **Windows:** en "Windows protegió su PC", haz clic en **Más información → Ejecutar de todas formas**.
- **macOS:** ábrela una vez con **clic derecho → Abrir**, o ve a **Ajustes del Sistema → Privacidad y seguridad → Abrir igualmente**. Si macOS dice que la app "está dañada", ejecuta `xattr -dr com.apple.quarantine "/Applications/NF-e Lens.app"`.
- **Linux:** en el AppImage, aplica `chmod +x` al archivo y ejecútalo.

Luego haz clic en uno de los **ejemplos ficticios** para verla funcionar sin tus propios archivos.

### Ejecutar desde el código

Requisitos: [Rust](https://rustup.rs) (stable), Node.js 20+ y, en Linux, las bibliotecas del webview (`libwebkit2gtk-4.1-dev librsvg2-dev`).

```bash
git clone https://github.com/SAMUKANINJA/nfe-validator-rust.git
cd nfe-validator-rust
npm ci
npm run tauri dev        # abre la app con recarga automática
npm run tauri build      # genera el instalador de tu sistema
cargo test --workspace   # ejecuta las pruebas (corre `npm run build` una vez antes)
```

### Arquitectura

El diagrama está en la sección en inglés.

- **`crates/nfe-core`** tiene todas las reglas y ningún acceso a disco ni red. Devuelve códigos estables como `totals.invoice_total` con los valores, y la interfaz los convierte en frases en cada idioma. La misma biblioteca serviría para una CLI, un servidor o WebAssembly.
- **`src-tauri`** expone un único comando, `validate_xml`, que corre fuera del hilo principal.
- **`src`** es la interfaz en React. Los ejemplos van incluidos en la app.

### Seguridad

- **Sin red, sin sistema de archivos, sin shell.** La app no instala plugins de Tauri y su archivo de capabilities solo permite `core:default`. El archivo se lee en la página y solo su texto llega a Rust.
- **Content Security Policy** permite solo los scripts de la propia app; el prototype está congelado.
- **Lectura de XML protegida contra XXE:** se rechaza cualquier `DOCTYPE` o entidad y la entrada se limita a 5 MB, 64 niveles y 200 mil elementos, así que un archivo malicioso no puede leer archivos locales ni agotar la memoria.
- Las pruebas envían XML mal formado, un ataque XXE, HTML y un archivo demasiado grande, y verifican que todo falle de forma limpia.
- El CI ejecuta `cargo audit` y `npm audit` en cada push.

### Pruebas

`cargo test --workspace` ejecuta pruebas unitarias de dígitos verificadores, de la clave y del lector XML, pruebas de integración con las cinco facturas de ejemplo y una prueba del comando de Tauri. El CI también ejecuta `rustfmt`, `clippy -D warnings` y la verificación de tipos de TypeScript.

Las facturas en [`samples/`](samples) son **ficticias** y las genera [`scripts/make_samples.py`](scripts/make_samples.py). Los CNPJ son números públicos de prueba, incluido el CNPJ alfanumérico de ejemplo de la Receita Federal.

### Sobre el proyecto

Hecho por Samuel Vieira con asistencia de IA, como proyecto de portafolio. Revisa estructura y cuentas: no valida la firma digital, el esquema XSD ni el estado de la factura en la SEFAZ.
