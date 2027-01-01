# Rattle Interop 한국어 안내

[37개 패키지별 기능과 원본](docs/INDEX.md) · [입출력 예제 42개](rattle_interop/examples.json) · [빌드와 언어별 연동](README.md)

기존 프로젝트에서 필요한 계산만 골라 쓸 수 있습니다. 각 패키지의 지원 범위와 입력 제한은 목록에 연결한 원본 커밋을 확인하세요. 외부 배포 패키지의 모든 API를 대체하지는 않습니다.

## 첫 실행

Linux에서 Python 3.10 이상과 Rust 1.90을 준비합니다. 다음 예제는 Rust로 실행합니다.

~~~sh
git clone https://github.com/daeyoungryu/rattle-interop.git
cd rattle-interop
python3 -m venv .venv
. .venv/bin/activate
python -m pip install '.[arrays]'
rattle-interop verify
rattle-interop build edit -b rust
rattle-interop demo edit -b rust
~~~

~~~python
from rattle_interop import call
print(call("edit", [("서울", "서울시")], backend="rust"))  # [1]
~~~

기본값은 연구용 프리뷰인 Rattle입니다. [설치 안내](README.md#build-with-rattle)에 명시한 버전의 rattle-run이 필요합니다. Linux x86-64와 AVX2 환경에서 확인했습니다. Rattle은 선언한 일부 속성을 검사합니다. 전체 동작과 다른 언어의 호출 코드까지 증명한 것은 아닙니다. Rust 빌드는 같은 계산 코드에서 선언을 제거해 컴파일합니다.

~~~sh
rattle-interop build all -b rattle
rattle-interop test all -b rattle
~~~

## 검증 범위

이 연동본의 37개 패키지에서 보조 함수 41개의 사후조건 140개를 확인했습니다. 그중 6개는 독립 저장소 원본에 검증용 함수를 추가한 연동본 전용 구현입니다. [패키지별 증명 대상](docs/ASSURANCE.md)에서 원문을 확인할 수 있습니다. 선언을 하나씩 거짓으로 바꾼 별도 빌드 140건은 모두 해당 함수의 증명 단계에서 거부됐습니다.

## 추가 연산

[P² 분위수 추정](accelerators/psquare)은 새로운 표본 묶음에 대해 psquare 1.1의 마지막 추정값을 계산합니다. 저장소를 내려받아 별도로 빌드합니다. Python 호출에서는 작은 입력의 프로세스 시작 비용이 커서 기존 경로가 유리했습니다. Rust·C·C++·Java 연동 예제가 있으며 이 기능은 위의 37개 패키지 집계와 별도입니다.

## 연동 방식 선택

- Python과 로컬 JSON Lines는 42개 기능을 모두 지원합니다. Node.js와 TypeScript의 call도 Python을 통해 같은 기능을 호출합니다. lttb와 pymannkendall은 NumPy가 필요합니다.
- Python 없이 쓰려면 [Rust 클라이언트](src/client.rs), [C 헤더](include/portable.h), [C++ 헤더](include/text_core.hpp), [Java 예제](examples/Smoke.java), [패키지별 연동 10종](native)을 확인하세요. 지원 기능은 경로별로 다릅니다.
- Java와 Node의 네이티브 문자열 점수는 UTF-16 단위입니다. 이모지처럼 여러 단위로 구성되는 문자는 Python의 코드 포인트 기준과 값이 달라질 수 있습니다.
- 짧은 입력에서는 프로세스 시작 비용이 계산 시간보다 클 수 있습니다. 실제 호출 경로와 분기 비용을 재는 [입력별 선택 방법](docs/ROUTING.md)을 참고하세요. 소형은 32회, 일반 입력은 16회씩 후보를 측정하고, 전환할 때는 분기 비용을 포함해 같은 횟수로 다시 확인합니다. 기본 동작은 개발자가 지정한 백엔드를 유지합니다.

개인 소유의 신뢰할 수 있는 빌드 경로를 사용하세요. 외부 요청에서 실행 파일 경로를 받지 마세요. 검증된 플랫폼과 전체 테스트 명령은 [영문 문서](README.md)에 있습니다.
