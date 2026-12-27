# NUCELVO 1.0.0

O objetivo é reunir inventário detalhado, monitoramento longo e diagnóstico de hardware em um aplicativo gratuito e offline. A comparação parte do NUCELVO 0.7.2, do manual local do HWMonitor de julho de 2026 (páginas 2 a 6) e da documentação oficial dos concorrentes.

## Comparativo e próximas etapas

| Prioridade | Referência | NUCELVO 1.0.0 | Próxima etapa |
| --- | --- | --- | --- |
| 1 | HWMonitor · gravação CSV | Exporta amostras recentes e grava sessões em CSV. | Validar gravação longa, início e parada, pausa, encerramento, falta de espaço e uso de memória. |
| 1 | CPU-Z · identificação de CPU | Modelo, núcleos, threads, cache, assinatura x86-64 e topologia nativa no Windows com contagens por classe de eficiência. | Validar a topologia em CPUs híbridas físicas. Expor frequências por núcleo ou política com identificação clara de frequência nominal, reportada e efetiva. Exibir soquete, codinome e processo quando houver fonte verificável. |
| 1 | HWMonitor e HWiNFO · telemetria de CPU e placa-mãe | CPU e RAM em tempo real. Windows tem zonas térmicas ACPI quando expostas. Linux usa os sensores que o kernel disponibiliza. | Cobrir temperatura de pacote e núcleo, potência, limites e throttling onde houver fonte confiável. Cobrir ventoinhas, tensões e correntes de placa-mãe quando o controlador fornecer canais identificáveis. |
| 1 | HWMonitor · GPU | NVIDIA no Windows via NVML e sensores expostos pelo Linux, inclusive relógios AMD em hwmon. Seletor de adaptador para leituras e gráfico. | Ampliar AMD e Intel no Windows. Priorizar temperatura, hotspot, memória, uso, potência e RPM. Verificar seleção e coleta em notebooks híbridos e máquinas com múltiplas GPUs. Distinguir capacidade do link PCIe, velocidade negociada e tipos de contadores. |
| 2 | CPU-Z · placa-mãe, RAM e SPD | Dados de BIOS/placa-mãe e módulos com capacidade, tipo, slot e velocidades disponíveis. Diagnóstico passivo de memória por eventos do Windows ou EDAC. | Chipset, slots e links PCIe quando identificáveis. Distinguir velocidade configurada, relógio e MT/s. Mostrar canais, timings, ECC e perfis JEDEC/XMP/EXPO apenas quando a fonte os informar. Registrar a cobertura do SPD por plataforma. |
| 2 | HWMonitor e CrystalDiskInfo · discos | Integridade NVMe e ATA no Windows, smartmontools opcional no Linux. Parte dos atributos ATA usa interpretação por modelo. | Ampliar modelos e interfaces. Mostrar temperatura ao vivo, leitura e escrita por disco, IOPS e latência com fonte e janela documentadas. Verificar SSD SATA, NVMe, pontes USB e a indisponibilidade atrás de RAID. |
| 2 | HWMonitor e HWiNFO · bateria, rede e dispositivos | Carga e alimentação na captura de inventário, tráfego agregado, monitores ativos no Windows. | Bateria com tensão, capacidade de projeto e carga plena, desgaste, taxa e ciclos quando disponíveis. Incluir tráfego por adaptador, Wi-Fi e detalhes de monitor que tenham fonte confiável. |
| 3 | HWMonitor · gráficos e personalização | Gráficos com duas curvas na mesma escala, histórico de 15 minutos, pausa, filtros, reinício de estatísticas, indicadores de utilização, tendências compactas e preferência de movimento. | Validar comparação com teclado e leitor de tela. Avaliar mais curvas e painéis simultâneos e reter a seleção de sensores. |
| 3 | HWiNFO e HWMonitor PRO · diagnóstico prolongado | Exportação TXT, HTML, JSON, CSV e gravação CSV. | Alertas locais com duração mínima e controle de repetição. Recuperar sessões por CSV e facilitar a comparação com registros anteriores. |
| 3 | CPU-Z · benchmark | Sem benchmark integrado. | Medir cargas curtas de CPU com resultados de um núcleo e de todos os núcleos. Versionar a carga e publicar variabilidade e condições de comparação. |

Manter em avaliação após a 1.0.0 o monitoramento remoto, o ranking público, a integração com bandeja/overlay, os testes de estresse e os adaptadores para equipamentos específicos. Usar relatórios HTML e JSON compartilháveis como fluxo offline. Revisar telemetria de NPU conforme houver acesso por interfaces suportadas e máquinas para comparação.

## Revisão da experiência

- A Visão geral resume os componentes e abre seus detalhes. A busca global parte da Visão geral e cada aba de inventário mantém seu filtro.
- A ficha da CPU separa identificação, núcleos e frequências, e cache. Revisar a ordem de leitura e a apresentação de módulos, adaptadores e unidades em máquinas com vários dispositivos.
- Verificar a navegação por teclado e a leitura de estados, fontes e unidades em uma sessão real de leitor de tela. Incluir o seletor nativo de arquivos, o gráfico comparativo e a prévia do relatório.
- Repetir a gravação com duração superior à retenção em memória. Verificar lacunas após pausa e suspensão, erro de escrita e coleta durante atualização do inventário.

## Validação contínua

- Comparar em hardware físico leituras equivalentes do NUCELVO e da ferramenta de referência, na mesma unidade, granularidade e janela. Publicar modelo, sistema, driver, permissões, fonte, tolerância e resultado na matriz de compatibilidade.
- Rodar com usuário padrão em Windows 11 x64 e Ubuntu 24.04 x86-64. Cobrir Intel e AMD, desktop e notebook, gráficos integrados e discretos, sistemas híbridos, SATA, NVMe, USB, hotplug, suspensão e hardware sem sensores acessíveis. Publicar a cobertura de cada plataforma anunciada.
- Verificar gravação e exportação durante uma coleta longa e sob falhas de E/S. Preservar lacunas, unidades, valores zero válidos e estados indisponíveis. Revisar a privacidade dos relatórios e das gravações.
- Validar inglês e português brasileiro, teclado, leitor de tela, escalas de 100% a 200%, desempenho e consumo de recursos.
- Validar instalação, atualização, versão portátil e remoção em ambiente limpo. Publicar binários e checksums correspondentes à tag e descrever limitações de cada pacote.

### Atualização a partir da 0.7.2

- O pacote local 1.0.0-rc.1 passou no ensaio de atualização isolada da 0.7.2. O teste verificou os checksums, o executável instalado, o atalho, a remoção e a preservação de um relatório.
- Manter o instalador x64 com nome `nucelvo-1.0.0-windows-x64-setup.exe` e digest SHA-256 válido nos metadados do GitHub. A 0.7.2 usa esses metadados para habilitar a instalação pelo aplicativo.
- Preparar instalador, ZIP portátil e `SHA256SUMS` no rascunho da versão. Conferir a correspondência com a tag antes de tornar a versão disponível.
- Validar a descoberta e a instalação pelo binário publicado da 0.7.2 em um perfil isolado. Em caso de limitação da API, o roteiro manual da 0.7.2 usa a página oficial de versões.

## Referências

- Monitoramento, sensores e histórico de versões. [HWMonitor](https://www.cpuid.com/softwares/hwmonitor.html) · [Manual de uso](https://download.cpuid.com/hwmonitor/hwm_readme.pdf) · [HWMonitor PRO](https://www.cpuid.com/softwares/hwmonitor-pro.html)
- Inventário, SPD e frequências. [CPU-Z](https://www.cpuid.com/softwares/cpu-z.html) · [CPU-Z Validator](https://valid.cpuid.com/)
- Análise de hardware, alertas e relatórios. [HWiNFO](https://www.hwinfo.com/about-software/)
- Diagnóstico de discos. [CrystalDiskInfo](https://crystalmark.info/en/software/crystaldiskinfo/)
