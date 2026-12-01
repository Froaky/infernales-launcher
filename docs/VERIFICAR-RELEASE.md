# Verificar una release

Cómo comprobar que un instalador de Infernales descargado es el que salió del código publicado y no fue alterado. Todo lo que sigue se hace **antes** de ejecutarlo.

Cada release (siempre en GitHub, en la pestaña *Releases*) trae estos archivos:

| Archivo | Qué es |
|---|---|
| `Infernales_X.Y.Z_x64-setup.exe` | El instalador de Windows. |
| `SHA256SUMS` | Las sumas SHA256 del instalador y del SBOM. |
| `Infernales_X.Y.Z_sbom.cdx.json` | El SBOM (lista de dependencias) en formato CycloneDX. |

Los tres los genera `.github/workflows/release.yml` en un ejecutor de GitHub, desde la etiqueta `vX.Y.Z`. Las releases son prerelease hasta nuevo aviso.

## 1. Comprobar el SHA256

Descargá el instalador y `SHA256SUMS` a la misma carpeta.

En PowerShell:

```powershell
Get-FileHash .\Infernales_0.5.0_x64-setup.exe -Algorithm SHA256
Select-String Infernales_0.5.0_x64-setup.exe .\SHA256SUMS
```

El hash de la primera línea tiene que ser igual (sin importar mayúsculas) al de la segunda. Con Git Bash o Linux alcanza con `sha256sum -c --ignore-missing SHA256SUMS`.

Esto solo prueba que el archivo bajó completo. **No prueba quién lo hizo**: quien reemplace el instalador en la release puede reemplazar también `SHA256SUMS`. Eso lo cubre el paso siguiente.

## 2. Comprobar la atestación de procedencia

La atestación es una firma de GitHub (Sigstore) que dice: "este archivo, con este hash, lo produjo este flujo de trabajo de este repositorio". No depende de nada de lo que está en la página de la release. Hace falta la [CLI de GitHub](https://cli.github.com/) (`gh`):

```powershell
gh attestation verify .\Infernales_0.5.0_x64-setup.exe --repo Froaky/infernales-launcher --signer-workflow Froaky/infernales-launcher/.github/workflows/release.yml
```

Si todo está bien, termina con `Verification succeeded!` y muestra el repositorio, el flujo de trabajo y la etiqueta o rama de origen. Lo que decide es el **código de salida** (`$LASTEXITCODE` en PowerShell, `echo $?` en Git Bash): 0 es éxito. En una terminal no interactiva, por ejemplo dentro de un script, el comando puede salir con 0 sin imprimir nada; para ver el detalle agregá `--format json`. Cualquier otra cosa (`no attestations found`, hash distinto, otro repositorio u otro flujo) significa que **no hay que instalarlo**. Lo mismo vale para el SBOM, cambiando el nombre del archivo.

## 3. Ver la firma de código

Mientras la release diga que **no está firmada**, es lo esperado que Windows muestre "editor desconocido" y que el paso siguiente informe `NotSigned`: los pasos 1 y 2 son la garantía.

Cuando el instalador esté firmado (ver [`FIRMA-DE-CODIGO.md`](FIRMA-DE-CODIGO.md)), el editor que se muestra es **SignPath Foundation**, dueña del certificado:

- En el Explorador: clic derecho sobre el instalador → *Propiedades* → pestaña *Firmas digitales* → *Detalles*. Tiene que decir que la firma es válida.
- En PowerShell:

  ```powershell
  Get-AuthenticodeSignature .\Infernales_0.5.0_x64-setup.exe | Format-List Status, StatusMessage, SignerCertificate
  ```

  `Status` tiene que ser `Valid`. Con `signtool verify /pa /v <archivo>` (Windows SDK) se ve la cadena de certificados completa.

La firma cambia los bytes del archivo, así que el SHA256 y la atestación de una release firmada corresponden al archivo **ya firmado**.

## 4. El SBOM

`Infernales_X.Y.Z_sbom.cdx.json` lista las dependencias que fijan `Cargo.lock` y `app/ui/package-lock.json` en esa etiqueta, incluidas las que solo se usan para compilar. Sirve para auditar o para alimentar un escáner de vulnerabilidades; no hace falta para instalar.
