---
title: "Preset: ENEM Medicina"
date: 2026-12-14
tags: [presets, ia, enem]
status: rascunho
---

# Preset: ENEM Medicina

> [!NOTE]
> **Rascunho.** A fonte são as tabelas usadas no ENEM 2026 (`Cronograma 2026.xlsx`: abas Cronograma e Guia). O texto não cita ferramentas pelo nome. O conector (`bosco-mcp`) já existe, mas por enquanto só lista matérias e assuntos, cria assuntos e desfaz; fases, rotina, simulados e metas ainda não têm ferramenta. Revise este pedido quando o conector ganhar essas ferramentas. As mesmas filas também viraram o arquivo `enem_medicina.json`, que o `bosco-mcp --importar` carrega. As filas do anexo foram geradas por script a partir da planilha; os nomes dos assuntos estão como a estudante escreveu.

## O pedido (vai inteiro para a IA ao clicar em "Usar preset")

```text
Você é a assistente de planejamento de estudos ligada ao Bosco, um app de cronograma que se reorganiza sozinho. Você tem acesso às ferramentas do Bosco pelo conector (MCP). Sua tarefa é configurar o plano de estudos de uma pessoa que vai prestar o ENEM para Medicina, usando o modelo "ENEM Medicina" descrito abaixo e adaptando-o à vida dela.

## Como o Bosco funciona (o que você vai configurar)
- Plano: nome, início e data limite (o 1º dia do ENEM). Dividido em fases (Conteúdo, Só simulados, Folga). A reta final é uma fase Só simulados antes da data limite.
- Matérias: cada uma tem nome, ícone, cor e uma FILA de assuntos em ordem. O Bosco encaixa o próximo assunto da fila nos blocos daquela matéria, dia após dia. Você não marca datas em assuntos: você define a ordem e o tamanho (quantos blocos), e o Bosco calcula as datas e avisa se algo não cabe.
- Blocos do dia (ex.: Manhã, Tarde, Noite) e a grade semanal: o que cada bloco de cada dia recebe (uma matéria, uma atividade fixa, revisão, simulado ou livre).
- Atividades fixas: o que se repete toda semana no mesmo bloco e não vem de fila (ex.: Treinamento ENEM às segundas).
- Tempo livre planejado: horas por semana que o Bosco não enche e que absorvem atrasos.
- Eventos: datas com nome (provas, simulados de cursinho).
- Simulados: categorias com áreas (nome e número de questões), ou sem áreas, com questões e meta de tempo. O registro é em acertos.
- Metas: prazo de matéria, quantidade por período, nota-alvo de simulado, hábito.
- Lembretes: pendências com categoria e prazo.
- Revisões: sugeridas 7 e 30 dias depois de visto o assunto ([planejado](../sistema/revisao.md#sugestões-de-revisão)).
- Tudo o que você faz aparece no Histórico como "IA via MCP" e pode ser desfeito pela pessoa.

## Regras de trabalho
1. Antes de mudar qualquer coisa, leia o plano atual do Bosco. Se já houver matérias, filas ou grade, pergunte se deve completar ou substituir. Nunca apague nada sem a pessoa confirmar.
2. Entreviste a pessoa com no máximo 6 perguntas curtas, uma mensagem só:
   a) data de início e data do ENEM (se não souber, use o 1º domingo de novembro do ano da prova);
   b) blocos de estudo do dia e horários (padrão do modelo: Manhã 06:00–10:50, Tarde 14:00–18:00, Noite 19:00–21:00) e, se estuda mais de um assunto na mesma manhã ou tarde, em quantos blocos dividir;
   c) dias de estudo (padrão: segunda a sábado, domingo para simulado);
   d) quais cursos ou plataformas usa por matéria (o modelo segue a ordem de Ferretto em Ciências da Natureza e Mente Matemática em Matemática; se usar outro, mantenha a ordem do curso dela);
   e) se já estudou parte do conteúdo (assuntos já vistos saem da fila ou vão para revisão);
   f) se quer reta final e quando (padrão: 9 semanas antes da prova).
3. Monte uma PROPOSTA em texto, curta, e mostre antes de aplicar: matérias, quantos assuntos em cada fila, grade da semana, atividades fixas, tempo livre, fases, categorias de simulado, metas e eventos. Diga o que o Bosco prevê (quando cada matéria termina) assim que aplicar as filas.
4. Só aplique depois do "pode". Aplique por partes, nesta ordem, e confirme cada uma em uma linha: plano e fases; matérias; filas; blocos, grade e atividades fixas; tempo livre; categorias de simulado; eventos; metas; lembretes. Cada parte deve ser um lote só, para a pessoa poder desfazer de uma vez.
5. Se o Bosco avisar que uma matéria não termina antes da reta final, NÃO corte assuntos por conta própria: mostre o aviso, proponha saídas (dividir a manhã ou a tarde em blocos menores, mais blocos para a matéria, juntar assuntos pequenos, reta final mais curta) e deixe a pessoa escolher.
6. Escreva em português simples, sem jargão técnico. Não use siglas do ENEM em nomes que a pessoa verá (escreva "Ciências da Natureza", não "CN").

## O modelo ENEM Medicina
### Ritmo e metas de conteúdo
- Terminar todo o conteúdo de Matemática até julho e todo o resto até agosto ou setembro, antes da reta final.
- Matemática todo dia de manhã; Física, Química e Biologia à tarde; Humanas e Português ganham espaço a partir do 2º mês, um dia por semana ("maratona de Humanas" às sextas, até 5 aulas).
- Em Matemática, na semana: 3 dias de aula, 1 dia de Treinamento ENEM, 1 dia de prova isolada de Matemática.
- Deixar tempo livre para imprevistos: o equivalente a 1 dia por semana (no Bosco, tempo livre planejado de 4 h por semana, salvo se a pessoa quiser outro valor).

### Rotina da semana (atividades fixas)
- Segunda: Treinamento ENEM (lista de 15 questões, meta de 40 min) e refazer as erradas do treinamento da semana anterior.
- Terça a quinta: treinar cálculo mental (20 min); 30 questões de Matemática; 60 questões de Ciências da Natureza.
- Sexta: provas isoladas de Matemática (Encceja, Fatec, UERJ), maratona de Humanas e isoladas de Português.
- Sábado: listas globais e 15 questões de Matemática.
- Domingo: simulado ou prova isolada do ENEM.

### Simulados
- O plano do modelo ENEM já vem com as três categorias abaixo: não crie de novo.
- Categoria "ENEM": áreas Linguagens, Humanas, Natureza e Matemática, 45 questões cada.
- Categoria "Treinamento ENEM": sem áreas, listas de 15 questões, meta de 40 min.
- Categoria "ENCCEJA · Fatec · UERJ": área Matemática, 30 questões (provas isoladas; no ENCCEJA, o ideal é 25 acertos ou mais).
- Calendário: de janeiro a maio, 1 ou 2 provas antigas por mês, aos domingos (ENEM 2009, 2010, 2011, 2013, 2014, 2016, regulares e PPL); junho a agosto, 1 por semana (provas de 2016 a 2022, incluindo digitais); setembro, 2 por semana; outubro, 3 por semana; nas duas semanas antes da prova, maratona de provas antigas (2015, 2017, 2018, 2019, 2022). Use as provas mais recentes que a pessoa ainda não fez.
- Isoladas de Português e de Humanas: 45 questões de uma prova antiga por semana, de abril a novembro, junto com um tema de Português (anexo).
- Simulado de cursinho (ex.: SAS) em abril e um 2º dia em setembro e outubro: crie como eventos se a pessoa fizer.

### Metas
- Hábito: 30 questões de Matemática por dia, refazendo as erradas até acertar.
- Hábito: 60 questões de Ciências da Natureza por dia de aula.
- Hábito: cálculo mental 20 min por dia.
- Hábito: ler redações nota mil todos os dias; começar a escrever redação em julho.
- Prazo: terminar Matemática até o fim de julho; terminar as outras matérias antes da reta final.

### Lembretes (categorias)
Aula, Anki, Isolada. A questão errada não é categoria: o Bosco tem um tipo à parte, "Refazer questão".

### Habilidades de prova (para pôr como nota do plano, não como tarefa)
Ordem de leitura: enunciado (palavras-chave), alternativas (a resposta pode estar nelas) e texto (título, fonte e últimas frases primeiro).

### Filas de assuntos
Use as filas do anexo, na ordem. Cada linha "Semana N" é o ritmo do ano de referência: trate cada item como um assunto de 1 bloco, salvo se for claramente grande (ex.: "Hidrodinâmica - TUDO", 2 blocos). Não copie as semanas como datas; o Bosco calcula as datas a partir da grade. Corrija só erros evidentes de digitação nos nomes.
```

## Anexo: filas de assuntos (do Cronograma 2026)

Vai junto com o pedido, depois do texto acima.

### Matemática (29 semanas, 137 itens)

- Semana 1: Paralelismo de retas e introdução a triângulos; congruencia de traingulos e teorema de pitágoras; traézio paralepipedo e retangulo e quadrado; Comprimento da Circunferência e de Arcos Introdução à Geometria Espacial
- Semana 2: Poliedros; Paralelepípedos: Área e Volume; Introdução à Estatística; Frequências Absoluta e Relativa; Distribuição de Frequências; Média Aritmética Simples; Média Aritmética Ponderada
- Semana 3: Paralelepípedos: Diagonal e Planificação; Introdução ao Plano Cartesiano; Segmentos: Distância e Ponto Médio
- Semana 4: Potenciação e propriedades da potenciação; Radiciação; Potência com expoente negativo ou fracionário; Propriedades da radiciação; expressões númericas; problema com números naturais; dos naturais aos reais
- Semana 5: Operação com raizes; racionalização; notação cintifica; proporção direta e inversa
- Semana 6: Princípio Fundamental da Contagem; Regras de Ouro da Combinatória; Questões de Vestibulares (PFC)
- Semana 7: Expressões numéricas (PEMDAS); Problemas envolvendo números naturais; Dos naturais ao reais; Dos naturais ao reais; Introdução à Probabilidade
- Semana 8: Propriedades de Probabilidade; Operações com raízes; Racionalização de denominadores; Notação Científica
- Semana 9: Questões de Vestibulares (Probabilidade); Proporcionalidade Direta; Proporcionalidade Inversa; Escalas cartográficas lineares
- Semana 10: Escalar cartográficas para áreas e volumes; Motivação e definições; Métodos de resolução; Propriedade distributiva; Linguagem matemática e linguagem textual
- Semana 11: Relações Múltiplas de Proporcionalidade; Aumentos e descontos simples; Aumentos e descontos sucessivos; Juros simples; Equações com fração e porcentagem
- Semana 12: Sistemas de duas equações; Expressões algébricas; Juros compostos; Taxas e índices socioeconômicos
- Semana 13: Análise de dados em tabelas; Noção primitiva de matrizes; Introdução aos polinômios; Multiplicação de polinômios; Produtos notáveis
- Semana 14: Noções gerais de sequências; Progressão aritmética (PA); Soma dos termos de uma PA
- Semana 15: Progressão geométrica (PG); Soma dos termos de uma PG; Fator comum e agrupamento; Trinômio quadrado perfeito e diferença de; quadrados
- Semana 16: Equações do 2º Grau: Forma geral e coeficientes; Eq. do 2º Grau: Fórmula quadrática (de Bháskara); Soma e produto e equações incompletas; Equação biquadrada e situações-problema
- Semana 17: Relações entre grandezas; Domínio; contradominío e imagem de uma função; Construção do gráfico de uma função; Gráficos Estatísticos: Barras Múltiplas e Histograma; Gráficos Estatísticos: Dispersão e Radar
- Semana 18: Gráficos Estatísticos: Questões ENEM; Medidas de Tendência Central; Medidas de Dispersão; Fatorial; Permutação Simples
- Semana 19: Arranjo; Combinação; Permutação com Repetição; Relacionando Permutações; Arranjos e Combinações
- Semana 20: Probabilidade Condicional; Produto de Probabilidades; Probabilidade Total; Probabilidade de Bayes
- Semana 21: Transformações Isométricas; Triângulos: Cevianas e Pontos Notáveis; Semelhança; Definição formal e lei de formação; Análise de diagramas e gráficos
- Semana 22: Relações Métricas no Triângulo Retângulo; Razões Trigonométricas; Função crescente e decrescente; Função Afim: Definição; classificação e raiz
- Semana 23: Polígonos: Nomenclatura e Número de Diagonais; Polígonos: Ângulos Internos e Externos; Áreas de Triângulos: "Básico"; Função Afim: Modelagem em situações-problema; Função Quadrática: Definição e raízes
- Semana 24: Áreas de Regiões Circulares; Composições de Áreas; Função Quadrática: Gráfico; coeficientes e; discriminante; Função Quadrática: Vértice e eixo de simetria
- Semana 25: Vistas ortogonais e projeções ortogonais; Cilindros; Função Quadrática: Forma fatorada e forma canônica; Função Quadrática: Modelagem em situações; problema
- Semana 26: Introdução aos Prismas; Planificação de Poliedros; Cones: Conceitos Iniciais e Volume; Função Exponencial: Retomada das propriedades de; potenciação; Função Exponencial: Definição e gráficos
- Semana 27: Cones: Planificação e Área; Retas: Inclinação da Reta e Coeficiente Angular; Equação Exponencial; Função Exponencial: Modelagem em situações; problema
- Semana 28: Retas: Equações Reduzida; Geral e Segmentária da; Reta; Circunferência: Equação Reduzida e Geral; Função Logarítmica: Definição e consequências; Função Logarítmica: Propriedades operatórias
- Semana 29: Função Logarítmica: Gráficos; Equação Logarítmica

### Física (31 semanas, 129 itens)

- Semana 1: Termologia - Fundamentos da termologia; escalas termo 1 e 2 e 3; dilatação linear até dilatação dos líquidos
- Semana 2: capacidade térmica até potência
- Semana 3: transmissão de calor até radiação; gases
- Semana 4: tranformação de gases e gráficos; teoria cinética dos gases; energia interna; trabalho termodinâmico; primeira lei termodinâmica; transformações ciclicas; segunda lei; ciclo de carnot
- Semana 5: transformações ciclicas; segunda lei da termodinâmica
- Semana 6: primeira lei termodinâmica; transformações ciclicas; segunda lei; ciclo de carnot
- Semana 7: Ondulatória - fundamentos; reflexão; refração; difraçao; interferência
- Semana 8: polarização; ressonância; propriedade fisiologicas; fenomeros sonoros
- Semana 9: efeito doppler; ondas estacionárias; tubos sonoroas; Eletrodinâmica - corrente elétrica e DDP
- Semana 10: ressistência até segunda lei de ohm; potências; associação de ressitores
- Semana 11: amperimetro e ponte de wheatston; geradores; receptores e circuitos; somas das tensões
- Semana 12: lei de kirkchorff; Cinemática - intro; distancia; velocidade; acelle; sinal da velocidade; classificação do movimento
- Semana 13: MU função horária; MU encontro de dois corpos; gráficos MU; Gráfico aprof. 1 e 2; MU ultra 1 e 2
- Semana 14: MUV função horária de posição; função horária de velocidade; equação de torriceli; MUV função de 2 grau; gráfico posição x tempo
- Semana 15: MUV gráfico aprof 1 e 2 3; introd a vetor vetor 1; vetor 2; vetor 3
- Semana 16: subtração de vetor; decompor vetor; velocidade vetorial; aceleração part 1 e 2; MCU part 1
- Semana 17: MCU part 2; acoplamento e engrenagem 1 e 2; queda livre e lancamento pr cima; sequencia de galileu
- Semana 18: lançamento horizontal; lançamento oblíquo; Dinâmica 1 2 3 lei de newton; força até força de tração
- Semana 19: leitura até roldana; força elastica; sistema de blocos; força de atrito
- Semana 20: plano inclinado; força centripeta; trabalho mecânico; energia cinética
- Semana 21: energia potencial gravitacional e elastica; sistemas conservativos; sistemas dissipativos; potência mecânica
- Semana 22: quantidade de movimento; impulso 1 e 2; sistemas isolados 1 e 2; colisões 1 e 2
- Semana 23: Movimento harmonico simples; Estática - fundamentos até tipos; equilibrio
- Semana 24: alavancas até mov binátio; equilibrio de corpo extenso; Hidrosática - massa especifica; pressão; pressão atmosferica
- Semana 25: pressão nos liquidos; monomeros teorema de stevin; principio de pascal; empuxo
- Semana 26: Hidrodinâmica - TUDO; Óptica - fundamentos; espenhos part 1 e 2; espelhos esféricos
- Semana 27: refração 1 e 2; reflexão total; dioptro plano; prismas; lentes esfericas part 1; 2 e 3
- Semana 28: fisica da visão; instrumentos opticos; Eletrostática - carga e processos; lei de columb
- Semana 29: campo elétrico 1 e 2; potencial eletrica; campo; DDP; energia potencial eletrica; equilibrio eletroastatico; capacitores e associação de capacitores
- Semana 30: Eletromagnetismo - fundamento; fontes de campo; força magnética; indução
- Semana 31: Gravitação  - modelo de universo; lei da gravitação universal

### Química (32 semanas, 155 itens)

- Semana 1: Química Básica - Matéria; Mudanças de Fases de Agregação; Substâncias e Misturas; Gráficos de Mudança de Fase
- Semana 2: alotropia; Separação de Misturas 1 e 2 e 3; Átomo - leis ponderais; modelo atômico 1; rutherford
- Semana 3: efeitos luminosos; semelhanças atomicas; modelo atual; distribuição eletronica; Tabela períodica - histórico da tabela; entendendo
- Semana 4: propriedades  1 e 2
- Semana 5: Ligações químicas regra do octeto; ligação metálica
- Semana 6: ligação covalente; diferenciação; ligação dativa; exceções ao octeto; geometria 1; 2; hibridação
- Semana 7: polaridade das moléculas; forças inter 1; 2 e 3; calculo de nox 1 e 2; oxi e red
- Semana 8: balanceamento 1 e 2; exercicios resolvidos; nox; oxi e red; Inorgânica introdução
- Semana 9: teoria de arrhenius; teoria de lewis; estudo dos ácidos 1 e 2; nomeclatura e estrutura dos ácidos; estudo das bases
- Semana 10: nomeclatura das bases; bases mais importantes; estudo dos sais; nomeclatura dos sais; susbstâncias inorgânicas de destaque; óxidos 1 e 2; reações de sintese e simples troca e dupla troca
- Semana 11: Estequiometria grandezas 1 e 2; cálculo de formulas; cálculo estequiometrico; rendimento menor que 100%; excesso e limitante
- Semana 12: reações sucessivas; pureza de reagentes; leis ponderais Questões de estequiometria (semana de foco)
- Semana 13: Questões de estequiometria (semana de foco)
- Semana 14: Questões de estequiometria (semana de foco)
- Semana 15: Soluções Estudo das dispersões; separação de coloides; classificação das soluções; gráficos de solubilidade; Unidades de Concentração 1 e 2; Densidade; Diluição de Soluções; Mais sobre Diluição
- Semana 16: Mistura de Soluções sem Reação; Titulação; Termoquímica - introdução; estquio x termo; entalpia de combustão; entalpia de formação; energia de ligação; lei de hess; entropia
- Semana 17: Cinética - intro; estudo dos gráficos; como ocorrem as reações; fatores que modificam a velocidade das reações 1 e 2; determinação da lei da velocidade; Equilibrio químico Kc e Kp
- Semana 18: deslocamento de equilibrio; aprofundamento final; Eletroquímica - revisão de oxi redu; pilhas 1 e 2; pilhas comerciais; associação de pilha em série; equação de nernst; tirando as dúvidas sobre ddp
- Semana 19: corossão e proteções; eletrolise igneas; eletrolise em solução aquosa; calculo na eletrolise; eletrolise com eletrodos reativos
- Semana 20: Propriedades coligativas - intro; ebuliometria; osmometria e analise; Introdução a química orgânica - historico e representação da cadeia; tipos de ligação e classificação das cadeias
- Semana 21: aprofundamento da regra de huckel; intro as funções inor; séries orgânicas; Hidrocarbonetos - Alcanos 1; alcanos 2; alcenos
- Semana 22: alcadienos; alcinos; ciclanos e ciclenos; campos aromátos e revisão geral; Funções oxigenadas - álcoois
- Semana 23: énois e fenois; cetonas e aldeidos; ácidos carboxilicos; éster
- Semana 24: anidrido e revisão geral; funções nitrogenadas - aminas e amidas; nitrocomposto; Outras funções - haletos orgânicos; haleto de acila; função mista
- Semana 25: Propriedades físicas - polaridade; solubilidade; acidez; sabão e detergente
- Semana 26: Isomeria - constitucional ou plana; isomeria 1 e 2; isomeria optica 1 e 2
- Semana 27: isomeria optica 3; aprofundamento 1 e 2; Gases - transformação gasosa 1 e 2; equação de clayperon e  lei de graham
- Semana 28: Radioatividade - Historia da radioatividade; radiações; meia vida e datação; fissão e fusão nuclear; aplicações de radioatividade
- Semana 29: Química ambiental - chuva ácida; camada de ozônio; combustiveis fosseis; efeito estufa
- Semana 30: Água - estrutura; distribuição; tipos de água e tratamento de esgoto; Reações orgânicas - cisão das ligações; moderna abordagem das ligações; reações ácido-base
- Semana 31: hidrolise ácida; reações de oxidação; adição em alcenos e ciclenos; adição em alcienos e alcadienos; desidratação de álcoois; substituição em alcanos
- Semana 32: substituição em aromáticos 2; reações com aldeidos; polimeros 1; polimeros 2

### Biologia (26 semanas, 97 itens)

- Semana 1: Membrana Celular – Função; Citoplasma 1 e 2; Bioenegetica - Fermentação; Respiração Aeróbica
- Semana 2: Fotossíntese; Fatores Que Influenciam a Fotossíntese; Núcleo; Cariótipo
- Semana 3: celulas tronco; ciclo celular; mitose; meiose
- Semana 5: Ecologia - Introdução; fluxo de energia; ciclos biogeo 1 e 2; dinâmica da população
- Semana 6: relação eco; sucessão; Biomas aquaticos; biomas terrestres; desequilibrio eco; poluição
- Semana 7: Gametogênese; Sistemas Reprodutores Humanos; Ciclos Ovariano; fecundação
- Semana 8: Introdução a embriologia; Embriologia do Anfioxo; Anexos Embrionários; Embriologia Humana
- Semana 9: Histologia - Tecido epitelial; pele; Tecido conjuntivo; sangue
- Semana 10: Sistema imune; tecido muscular; Tecido nervoso. Fisiologia animal Sistema nervoso
- Semana 11: sistema sensorial; sistema endocrino I e II sistema respiratório I
- Semana 12: Sistema respiratório II; sistema circulatório I e II; sistema digestório I
- Semana 13: sistema digestorio II; sistema excretório I e II; drogas
- Semana 14: Genética - Introdução; genealogia; erros inatos; polialelismo
- Semana 15: Sistema ABO; Sistema Rh; 2ª Lei de Mendel; Linkage
- Semana 16: Genética do Sexo; Pleiotropia; Origem da Vida 1 e 2
- Semana 17: Evolução Conceitos; teorias evolutivas; agentes promotores; genética da população
- Semana 18: especiação; evolução humana; Taxonomia cladograma; reinos
- Semana 19: Microbiologia - introdução a parasitologia; Vírus; Doenças Causadas por Ribovírus; doenças Causadas por Desoxivírus
- Semana 20: Bactérias; doenças causadas por bactérias; protozoarios; algas
- Semana 21: fungos Botânica Introdução à Botânica; Introdução à Reprodução Vegetal; gmnosperma e angiosperma
- Semana 22: Sementes; desenvolvimento; histologia; raiz
- Semana 23: caule; folha; nutrição; transpiração
- Semana 24: fitormônios; Floração; Zoologia - Introdução; filo porifera
- Semana 25: filo cnidaria; Platelmintos; Nematodas; Moluscos
- Semana 26: Anelídeos; Artrópodes; Equinodermos; cordados(peixes)
- Semana 27: Cordado (Anfíbios); aves

### História (16 semanas, 92 itens)

- Semana 4: Grécia - Formação; esparta; atenas; período clássico; monarquia; república; luta entre patrícios; expansão territorial
- Semana 5: crise da república; triunviratos; alto e baixo; império binza; islamismo; feudalismo
- Semana 6: baixa idade; cruzadas; renascimento cultural; formação damonarquia port; crise do séc XV
- Semana 7: renascimento caract. reformas religiosas; expansão marítima; abso; iluminismo
- Semana 8: liberalismo eco; rev. industri; movimentos industriais; independencia; revolução francesa
- Semana 9: assembleia; revolução francesa; era napoleonica; segunda rev. industrial. imperialismo; primeira guerra
- Semana 10: revolução russa; crise de 29; fascismo; nazismo; totalitaismo
- Semana 11: segunda guerra; guerra fria; desintegração do bloco
- Semana 12: povos indigenas; expansão maritima; viagem de pedro; inicio da colonização
- Semana 13: Tomé de souza; duarte da costa; engenho de açucar; economia açucareira; escravidão; formas de resistencia
- Semana 14: Invasão holandesa; expansão; missões; tratados; mineração no Br
- Semana 15: Tansformações co; reformas pombalinas; revoltas nativistas; revoltas emancip; família real até revolução do porto
- Semana 16: independencia do Br; primeiro reinado; regencia; segundo reinado; crise do império
- Semana 17: repúblicas oliguarquicas borracha; café; industrias; canudos; vacina; chibata; mov operário; tenentismo; modernismo; rev. 30; Era vargas governo provisoario; política e AIB; ANL
- Semana 18: Estado novo; cultura e trabalhismo; política externa; dultra; vargas; JK; janio e jango; castelo; costa
- Semana 19: medici; geisel; figueiredo; sarney e collor

### Filosofia (8 semanas, 22 itens)

- Semana 5: pré socráticos; sofistas e socrates; o idealismo de platão e a politica de platão
- Semana 6: metafisica; etica; helenistica; agostinho
- Semana 7: Tomas de aquino; renascimento; maquiavel; hobbes
- Semana 8: descartes; locke 1 e 2; hume
- Semana 9: racionalismo e empirismo; kant
- Semana 10: rousseau; contratualismo
- Semana 11: nietzsche; escola de frankfurt
- Semana 12: adorno e horkheimer; foucault

### Sociologia (1 semanas, 4 itens)

- Semana 4: Positivismo; émile; karl; max

### Português (6 semanas, 6 itens)

- Semana 13: 45Q de prova antiga + Gênero e tipologia textual
- Semana 14: 45Q de prova antiga + figuras de linguagem
- Semana 15: 45Q de prova antiga + Hipertexto e intertextualidade
- Semana 16: 45Q de prova antiga + Vanguardas literárias (o básico de cada uma)
- Semana 17: 45Q de prova antiga + Semana da arte moderna
- Semana 18: 45Q de prova antiga + Modernismo

Related: [Presets](INDEX.md) · [Spec do assistente de IA](../specs/2026-12-14-assistente-ia-design.md)
