import {
  AtomIcon,
  BankIcon,
  BookOpenIcon,
  BookOpenTextIcon,
  BracketsCurlyIcon,
  BrainIcon,
  BriefcaseIcon,
  CalculatorIcon,
  CameraIcon,
  ChartLineUpIcon,
  ChartPieIcon,
  ChatTextIcon,
  CodeIcon,
  CompassIcon,
  CpuIcon,
  CurrencyDollarIcon,
  DatabaseIcon,
  DnaIcon,
  FilmSlateIcon,
  FirstAidIcon,
  FlaskIcon,
  FunctionIcon,
  GavelIcon,
  GlobeIcon,
  GraduationCapIcon,
  HeartbeatIcon,
  LeafIcon,
  LightbulbIcon,
  MapTrifoldIcon,
  MathOperationsIcon,
  MicroscopeIcon,
  MusicNotesIcon,
  PaintBrushIcon,
  PaletteIcon,
  PenNibIcon,
  PercentIcon,
  PillIcon,
  PlanetIcon,
  PlantIcon,
  QuotesIcon,
  RulerIcon,
  ScalesIcon,
  ScrollIcon,
  SigmaIcon,
  TerminalWindowIcon,
  TestTubeIcon,
  TranslateIcon,
  UsersThreeIcon,
  type Icon,
} from '@phosphor-icons/react';

/** O nome gravado (o do Phosphor), o desenho, o nome falado e as palavras da busca. */
type OpcaoDeIcone = [nome: string, Icone: Icon, rotulo: string, palavras?: string];

/** Os 48 ícones de matéria nos 8 campos do desenho ("Configuração — nova matéria"), na ordem dele. */
export const CAMPOS_DE_ICONES: [campo: string, icones: OpcaoDeIcone[]][] = [
  [
    'Exatas',
    [
      ['sigma', SigmaIcon, 'Soma', 'matemática'],
      ['function', FunctionIcon, 'Função', 'matemática cálculo'],
      ['math-operations', MathOperationsIcon, 'Operações', 'matemática contas'],
      ['calculator', CalculatorIcon, 'Calculadora', 'cálculo'],
      ['ruler', RulerIcon, 'Régua', 'geometria medida'],
      ['percent', PercentIcon, 'Porcentagem', 'estatística juros'],
    ],
  ],
  [
    'Natureza',
    [
      ['atom', AtomIcon, 'Átomo', 'física'],
      ['flask', FlaskIcon, 'Frasco', 'química laboratório'],
      ['dna', DnaIcon, 'DNA', 'biologia genética'],
      ['leaf', LeafIcon, 'Folha', 'ecologia botânica'],
      ['microscope', MicroscopeIcon, 'Microscópio', 'biologia ciência'],
      ['planet', PlanetIcon, 'Planeta', 'astronomia ciência'],
    ],
  ],
  [
    'Humanas',
    [
      ['globe', GlobeIcon, 'Globo', 'geografia mundo'],
      ['scroll', ScrollIcon, 'Pergaminho', 'história'],
      ['bank', BankIcon, 'Instituição', 'política estado filosofia'],
      ['users-three', UsersThreeIcon, 'Pessoas', 'sociologia sociedade'],
      ['scales', ScalesIcon, 'Balança', 'direito justiça filosofia'],
      ['map-trifold', MapTrifoldIcon, 'Mapa', 'geografia'],
    ],
  ],
  [
    'Linguagens',
    [
      ['book-open-text', BookOpenTextIcon, 'Livro com texto', 'português literatura'],
      ['pen-nib', PenNibIcon, 'Pena', 'redação escrita'],
      ['translate', TranslateIcon, 'Tradução', 'idiomas inglês espanhol'],
      ['chat-text', ChatTextIcon, 'Conversa', 'comunicação'],
      ['quotes', QuotesIcon, 'Aspas', 'citação literatura'],
      ['book-open', BookOpenIcon, 'Livro', 'leitura'],
    ],
  ],
  [
    'Tecnologia',
    [
      ['code', CodeIcon, 'Código', 'programação'],
      ['terminal-window', TerminalWindowIcon, 'Terminal', 'linha de comando'],
      ['cpu', CpuIcon, 'Processador', 'computador hardware'],
      ['database', DatabaseIcon, 'Banco de dados', 'sql'],
      ['brackets-curly', BracketsCurlyIcon, 'Chaves', 'código programação'],
      ['lightbulb', LightbulbIcon, 'Lâmpada', 'ideia projeto'],
    ],
  ],
  [
    'Artes',
    [
      ['palette', PaletteIcon, 'Paleta', 'pintura'],
      ['music-notes', MusicNotesIcon, 'Música', 'notas'],
      ['paint-brush', PaintBrushIcon, 'Pincel', 'pintura desenho'],
      ['camera', CameraIcon, 'Câmera', 'fotografia'],
      ['film-slate', FilmSlateIcon, 'Claquete', 'cinema filme vídeo'],
      ['compass', CompassIcon, 'Bússola', 'design arquitetura'],
    ],
  ],
  [
    'Saúde',
    [
      ['heartbeat', HeartbeatIcon, 'Coração', 'cardiologia'],
      ['first-aid', FirstAidIcon, 'Primeiros socorros', 'enfermagem medicina'],
      ['brain', BrainIcon, 'Cérebro', 'psicologia neurologia'],
      ['pill', PillIcon, 'Comprimido', 'farmácia remédio'],
      ['test-tube', TestTubeIcon, 'Tubo de ensaio', 'exame química'],
      ['plant', PlantIcon, 'Planta', 'nutrição botânica'],
    ],
  ],
  [
    'Negócios e direito',
    [
      ['chart-pie', ChartPieIcon, 'Gráfico de pizza', 'administração estatística'],
      ['currency-dollar', CurrencyDollarIcon, 'Dinheiro', 'economia finanças'],
      ['briefcase', BriefcaseIcon, 'Maleta', 'trabalho'],
      ['chart-line-up', ChartLineUpIcon, 'Gráfico de linha', 'marketing crescimento'],
      ['gavel', GavelIcon, 'Martelo', 'lei justiça'],
      ['graduation-cap', GraduationCapIcon, 'Formatura', 'faculdade curso'],
    ],
  ],
];

// o núcleo guarda só o nome
const ICONES: Record<string, Icon> = Object.fromEntries(CAMPOS_DE_ICONES.flatMap(([, icones]) => icones.map(([nome, Icone]) => [nome, Icone])));

export const iconeDaMateria = (nome: string): Icon => ICONES[nome] ?? BookOpenIcon;

/** As 19 cores que a janela da matéria oferece: o token gravado e o nome falado. */
export const CORES: [grupo: string, cores: [token: string, nome: string][]][] = [
  [
    'De matéria',
    [
      ['materia/mat', 'Roxo'],
      ['materia/fis', 'Azul'],
      ['materia/qui', 'Rosa'],
      ['materia/bio', 'Verde'],
      ['materia/lin', 'Laranja'],
      ['materia/hum', 'Marrom'],
      ['materia/nat', 'Verde-água'],
    ],
  ],
  [
    'Pastéis prontos',
    [
      ['paleta/rosa', 'Rosa pastel'],
      ['paleta/vermelho', 'Vermelho pastel'],
      ['paleta/laranja', 'Laranja pastel'],
      ['paleta/amarelo', 'Amarelo pastel'],
      ['paleta/lima', 'Lima pastel'],
      ['paleta/verde', 'Verde pastel'],
      ['paleta/teal', 'Verde-azulado pastel'],
      ['paleta/ciano', 'Ciano pastel'],
      ['paleta/azul', 'Azul pastel'],
      ['paleta/indigo', 'Índigo pastel'],
      ['paleta/violeta', 'Violeta pastel'],
      ['paleta/uva', 'Uva pastel'],
    ],
  ],
];

/** O token de cor da matéria (`materia/mat`, `paleta/rosa`) como variáveis do tema: fundo e texto (AA). */
export function coresDaMateria(token: string): { fundo: string; texto: string } {
  // matéria de banco antigo, sem token: cor neutra do tema em vez de `var(--materia-)`
  if (token === '') return { fundo: 'var(--ligado)', texto: 'var(--texto-primario)' };
  if (token.startsWith('paleta/')) return { fundo: `var(--${token.replace('/', '-')})`, texto: 'var(--texto-primario)' };
  const nome = token.replace('materia/', '');
  return { fundo: `var(--materia-${nome})`, texto: `var(--materia-${nome}-texto)` };
}
