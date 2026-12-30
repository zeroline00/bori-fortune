const STRINGS = {
  ko: {
    hello: '저를 누르면 오늘 운세를 봐 드려요.', todo: '할 일', fun: '재미로 보는 운세예요.',
    askPlaceholder: '보리에게 물어보기', send: '보내기', thinking: '생각 중', close: '닫기', again: '운세', settings: '설정',
    waiting: '{folder}에서 승인을 기다려요!', done: '{folder} 작업이 끝났어요!', fail: '{folder}에서 문제가 생겼어요.',
    noticeClaude: '질문은 내 컴퓨터의 Claude Code를 통해 Anthropic으로 보내지고, 내 사용량이 들어요. 파일은 읽거나 바꾸지 못해요.',
    ok: '알겠어요', avatarSet: '새 모습 어때요?', badImage: '이 그림은 쓸 수 없어요. PNG·JPG·GIF·WebP (10MB까지)만 돼요.',
    errors: {
      no_claude: 'Claude Code를 못 찾았어요. 설치·로그인하거나 설정에서 Ollama를 골라 주세요.',
      old_claude: 'Claude Code를 업데이트해 주세요.', no_ollama: 'Ollama가 꺼져 있거나 모델이 없어요.',
      timeout: '답이 너무 오래 걸려서 멈췄어요.', failed: '답을 받지 못했어요. 로그인과 사용량을 확인해 주세요.',
      busy: '아직 앞의 질문을 생각 중이에요.', off: '물어보기가 꺼져 있어요. 설정에서 켤 수 있어요.', too_long: '질문이 너무 길어요.',
    },
    s: {
      title: '보리 설정', home: '보리는 인스타툰의 햄스터 개발자예요.', general: '기본', language: '언어', auto: '시스템 언어', size: '크기', small: '작게', medium: '보통', large: '크게',
      birthday: '생일 (선택, 내 컴퓨터에만 저장)', year: '년', month: '월', day: '일', lunar: '음력', leap: '윤달', clear: '지우기', save: '저장', saved: '저장했어요.',
      badDate: '날짜를 확인해 주세요.',
      avatar: '아바타', avatarHelp: '한 장만 넣어도 움직여요. PNG·JPG·GIF·WebP, 10MB까지.', normal: '평소', happy: '기쁨', worried: '걱정', sleep: '잠', choose: '그림 고르기', reset: '보리로 되돌리기',
      ai: '물어보기', aiOff: '끄기', model: '모델', claudeFound: 'Claude Code 있음', claudeMissing: 'Claude Code를 못 찾았어요', ollamaMissing: 'Ollama 모델이 없어요',
      agent: 'Claude Code 상황 알림', agentHelp: '아래 내용을 설정 파일에 더합니다. 기존 항목은 그대로 두고 백업도 남겨요. 대화 내용은 저장하지 않아요. 앱을 지우기 전에 끊어 주세요.',
      folder: 'Claude 설정 폴더', show: '더할 내용 보기', connect: '위 내용을 더해 연결', disconnect: '연결 끊기', on: '연결됨', off: '연결 안 됨',
      hookErrors: { broken: '설정 파일이 깨져 있어 손대지 않았어요.', not_object: '설정 파일 형식이 예상과 달라 손대지 않았어요.', no_dir: '그 폴더가 없어요.', move_app: '앱을 응용 프로그램 폴더로 옮긴 뒤 다시 열어 주세요.' },
    },
  },
  en: {
    hello: 'Click me for today’s fortune.', todo: 'To do', fun: 'Just for fun.',
    askPlaceholder: 'Ask Bori', send: 'Send', thinking: 'Thinking', close: 'Close', again: 'Fortune', settings: 'Settings',
    waiting: '{folder} is waiting for your approval!', done: '{folder} is done!', fail: 'Something went wrong in {folder}.',
    noticeClaude: 'Your question goes to Anthropic through the Claude Code on this computer and uses your plan. I cannot read or change files.',
    ok: 'Got it', avatarSet: 'How do I look?', badImage: 'I can’t use that picture. PNG, JPG, GIF or WebP up to 10MB only.',
    errors: {
      no_claude: 'I can’t find Claude Code. Install and log in, or pick Ollama in Settings.',
      old_claude: 'Please update Claude Code.', no_ollama: 'Ollama is off or has no model.',
      timeout: 'That took too long, so I stopped.', failed: 'No answer. Check your login and usage limit.',
      busy: 'Still thinking about the last one.', off: 'Asking is turned off. You can turn it on in Settings.', too_long: 'That question is too long.',
    },
    s: {
      title: 'Bori settings', home: 'Bori is the hamster developer from our Instagram comic.', general: 'General', language: 'Language', auto: 'System language', size: 'Size', small: 'Small', medium: 'Medium', large: 'Large',
      birthday: 'Birthday (optional, stays on this computer)', year: 'Year', month: 'Month', day: 'Day', lunar: 'Lunar', leap: 'Leap month', clear: 'Clear', save: 'Save', saved: 'Saved.',
      badDate: 'Please check the date.',
      avatar: 'Avatar', avatarHelp: 'One picture is enough to animate. PNG, JPG, GIF or WebP, up to 10MB.', normal: 'Normal', happy: 'Happy', worried: 'Worried', sleep: 'Asleep', choose: 'Choose picture', reset: 'Back to Bori',
      ai: 'Ask', aiOff: 'Off', model: 'Model', claudeFound: 'Claude Code found', claudeMissing: 'Claude Code not found', ollamaMissing: 'No Ollama model',
      agent: 'Claude Code status', agentHelp: 'This is added to your settings file. Existing entries stay, and a backup is kept. No conversation text is stored. Disconnect before deleting the app.',
      folder: 'Claude config folder', show: 'What will be added', connect: 'Add the above and connect', disconnect: 'Disconnect', on: 'Connected', off: 'Not connected',
      hookErrors: { broken: 'The settings file is broken, so I left it alone.', not_object: 'The settings file has an unexpected shape, so I left it alone.', no_dir: 'That folder does not exist.', move_app: 'Move the app to Applications and open it again.' },
    },
  },
};

export const strings = (lang) => STRINGS[lang] ?? STRINGS.en;
export const fill = (text, values) => text.replace(/\{(\w+)\}/g, (_, k) => values[k]);
