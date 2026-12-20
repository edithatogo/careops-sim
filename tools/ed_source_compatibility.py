"""Keep historical ED qualification immutable; require exact migration evidence."""
import copy
import contextvars
from contextlib import contextmanager
from functools import wraps
import hashlib
import json
import subprocess
import tomllib
from pathlib import Path

SOURCE = 'crates/careops-ed/src/lib.rs'
RECEIPT = 'conductor/evidence/polars-integration-20261103/source-compatibility.json'
DATA_RECEIPT = 'conductor/evidence/polars-integration-20261103/data-source-compatibility.json'
DATA_PROMOTION = 'f34750533c07e9e868481606e5fe5c89ec9b76be'
DATA_RECEIPT_COMMIT = '43511e665706cf31c434758675ce291d8c12547b'
NATIVE_RECEIPT = 'conductor/evidence/polars-integration-20261103/native-reader-source-compatibility.json'
NATIVE_SOURCES = ('crates/careops-ed/src/native_output.rs', 'crates/careops-ed/src/native_reader.rs',
                  'crates/careops-ed-cli/src/lib.rs', 'crates/careops-ed-cli/src/main.rs')
METADATA_EDGES = {
    'polars-arrow-format': {'version': '=0.2.1', 'default-features': False, 'features': ['ipc'], 'optional': True},
    'polars-parquet-format': {'version': '=0.1.0', 'default-features': False, 'optional': True},
}
NATIVE_RECEIPT_COMMIT = '1b6ca2deaead85f1bc0da50c1d6aa00df54e2cba'
FORMAT_RECEIPT = 'conductor/evidence/polars-integration-20261103/native-reader-format-source-compatibility.json'
# Exact reviewed rustfmt-only successor; unknown reader changes still refuse.
FORMATTED_READER_SHA = '67c60a7a39c1bfb54769cbcccde6a44904f4d428c071435566d8411570dfb59d'
CLI_RECEIPT = 'conductor/evidence/polars-integration-20261103/native-cli-source-compatibility.json'
CLI_DRIVERS = ('tools/ed_native_benchmarks.py', 'tools/ed_native_benchmark_process.py')
CLI_SOURCES = ('crates/careops-ed-cli/src/lib.rs', 'crates/careops-ed-cli/src/main.rs')
HISTORICAL_RECEIPT_COMMIT = '079c061d2bcc5a5fda373a3f9236d09235a2bca8'
REFERENCE = 'conductor/evidence/r103-remote-20261029/parity.json'
DRIVERS = ('tools/ed_benchmarks.py', 'tools/ed_benchmark_process.py',
           'crates/careops-ed/examples/one_patient.json')
JOIN_COMMIT = '99cb1c74ca93d9721e86e353ffb41d97aa4e7046'
JOIN_PATH = 'conductor/evidence/a7-two-consumer-20261103/join.json'

# Bound in a SECOND source commit to the FIRST actual qualified adoption commit.
# Keep placeholder until that immutable source+actual receipt commit exists.
SHARED_QUALIFICATION_COMMIT = 'a61f259ff3e553db8442b150bd767548ef9c6b73'
SHARED_DATA_PROMOTION = '473ff2c0e640a7e457f500593f6ea1f06602ab35'
SHARED_RUNTIME = '07410266bf54b6f73c59db2f8cbfbc5697c53734'
SHARED_POLARS = '96439685eb2f95108f51087d2b76091917f2593c'
SHARED_RECEIPT = 'conductor/evidence/polars-shared-import-20261104/source-compatibility.json'
CLI_RECEIPT_COMMIT = 'b0ddd0c1ea02b99667a643199051b3e303a35b8e'
FORMAT_RECEIPT_COMMIT = '7b9892b28bfabe7f26f7fa9d292f74ba0d6484bb'
# Only these promotion-critical sources are frozen by this explicit profile.
SHARED_SOURCES = (
    'Cargo.toml', 'Cargo.lock', 'crates/careops-ed/Cargo.toml',
    'crates/careops-birthing-cli/Cargo.toml',
    'crates/careops-ed/src/native_output.rs', 'crates/careops-ed/src/native_reader.rs',
    'crates/careops-ed-cli/src/lib.rs', 'crates/careops-ed-cli/src/main.rs',
    'crates/careops-birthing-cli/src/lib.rs', 'crates/careops-birthing-cli/read_batch.py',
    'crates/careops-ed/test_native_output.py', 'crates/careops-ed/test_native_files.py',
    'tests/r143_native_domain_ffi.rs', 'tools/ed_native_benchmarks.py',
    'tools/ed_native_benchmark_process.py',
)
# Immutable actual source/receipt checkpoint; historical Polars anchors stay intact.
SHA2_QUALIFICATION_COMMIT = 'e44946bfad91cc4ac74912c55ccf7ff8539a8a85'
SHA2_RECEIPT = 'conductor/evidence/sha2-r51-implementation-20261104/qualified-source.json'
SHA2_SOURCES = (
    'crates/careops-ed/src/api_runner.rs', 'crates/careops-ed/build.rs',
    'crates/careops-ed/tests/r51_sha2_contract.rs',
    'crates/careops-ed/tests/r113_recovery.rs',
    'crates/careops-ed/tests/c63_compatibility_replay_performance.rs',
)

# Immutable Tempfile adoption checkpoint; original Polars/SHA2 anchors are retained.
TEMPFILE_BASE_COMMIT = '20801f11dfa2af9bc3389a4bd931a787bcbc8534'
TEMPFILE_QUALIFICATION_COMMIT = 'e0911cccc73988e1d8faf900cdde1b225ad045be'
TEMPFILE_INITIAL_COMMIT = '006545af178185b7dbe84933423e524d33c39ed7'
TEMPFILE_INITIAL_RECEIPT = 'conductor/evidence/tempfile-r54-implementation-20261105/qualified-source.json'
TEMPFILE_RECEIPT = 'conductor/evidence/tempfile-r54-implementation-20261105/qualified-source-v2.json'
TEMPFILE_MANIFESTS = ('crates/careops-core/Cargo.toml', 'crates/careops-ed/Cargo.toml',
                      'crates/careops-ed-cli/Cargo.toml')
TEMPFILE_SOURCES = (
    'Cargo.lock',
    'crates/careops-core/Cargo.toml',
    'crates/careops-core/src/experiment/io.rs',
    'crates/careops-core/tests/experiment_runner_contract.rs',
    'crates/careops-core/tests/logistics_consumer.rs',
    'crates/careops-core/tests/profile_loader_tests.rs',
    'crates/careops-core/tests/r54_tempfile_contract.rs',
    'crates/careops-ed-cli/Cargo.toml',
    'crates/careops-ed-cli/tests/c63_native_contract.rs',
    'crates/careops-ed-cli/tests/consumer_contract.rs',
    'crates/careops-ed-cli/tests/execution_capabilities.rs',
    'crates/careops-ed-cli/tests/native_cli.rs',
    'crates/careops-ed/Cargo.toml',
    'crates/careops-ed/tests/e32_batch_and_checkpoint_tests.rs',
    'crates/careops-ed/tests/ed_ward_community_composition.rs',
    'crates/careops-ed/tests/r111_capture_boundaries.rs',
)

# First actual eight-enum implementation and independent prior qualification.
THISERROR_BASE_COMMIT = '483cd84d58572db3b945658f57be080751a1c181'
THISERROR_QUALIFICATION_COMMIT = '7e8c271ed2ba57af77a8e623ffdf75897be6bb40'
THISERROR_QUALIFICATION = 'conductor/evidence/thiserror-r562-qualification-20261105/qualification.json'
THISERROR_RECEIPT = 'conductor/evidence/thiserror-r57-implementation-20261105/qualified-source.json'
THISERROR_ERROR_SOURCES = tuple(
    f'crates/careops-{crate}/src/{name}.rs'
    for crate, names in [('core', ('capacity', 'identity', 'birth', 'transfer')),
                         ('ed', ('arrivals', 'identity', 'operations', 'composite_fixture'))]
    for name in names)
THISERROR_SOURCES = tuple(sorted(set(TEMPFILE_SOURCES) | set(THISERROR_ERROR_SOURCES) | {
    'fuzz/Cargo.lock',
    'crates/careops-core/tests/r57_thiserror_contract.rs',
    'crates/careops-core/tests/fixtures/r57_error_core.json',
    'crates/careops-ed/tests/r57_thiserror_contract.rs',
    'crates/careops-ed/tests/fixtures/r57_error_ed.json',
}))

# First actual dev-contract checkpoint and its independently frozen qualification.
PROPTEST_BASE_COMMIT = 'dfc11e803d2548804512b5c5359dc1eb117bc01f'
PROPTEST_QUALIFICATION_COMMIT = '2911b93d92aab8dc106c55aa50eea587d516df87'
PROPTEST_QUALIFICATION = 'conductor/evidence/proptest-r592-qualification-20261105/qualification.json'
PROPTEST_RECEIPT = 'conductor/evidence/proptest-r60-implementation-20261105/qualified-source.json'

# The later runtime is a new bounded parity checkpoint, not a renewed A7.
CURRENT_RUNTIME = '44261eb5cf8275f132f63a3396903d116d701dbe'
# Public checkpoints carry the verified source and the unmodified execution receipts.
CURRENT_SOURCE_COMMIT = '09ba7f3078a7eb191381bcb974518a470e546fdd'
CURRENT_RECEIPT_COMMIT = CURRENT_SOURCE_COMMIT
CURRENT_RECORDED_SOURCE = ('05fac6e8beb6679b20aed0019749d7fae81d6b1e', '2a47c2de4887781aff88d0157255384f5758e8bb')
CURRENT_RECEIPT_SHA256 = '076d3c66ac1c54510a98740198265868b0f2a9ec43076168309dd7e76c5a39ec'
CURRENT_RECEIPT = 'conductor/evidence/kairos-44261eb-ed-parity-20261122/qualified-source.json'
CURRENT_RUNTIME_SOURCE_SHA256 = 'b64b85262d73b92ea3d8d6e63e7db0a15351a89e61825177bfa81071b0ad1d70'
OWNER_CONTRACT = 'conductor/evidence/d2.4-kairos-contract.json'
GPU_RUNTIME = '7426bd7386b5ad885f8406e13dd9323de9ed2768'
GPU_SOURCE_COMMIT = 'c8f5e236f23025e5cf93eece3333ed4c842ad987'
GPU_RECORDED_SOURCE = ('d37902f3dce0a82b00c3083fa3e20e155aa50bd4', 'd92e32b8f3310f0c7435e87165095f19f12f284a')
GPU_RECEIPT = 'conductor/evidence/kairos-gpu-atomicity-20261201/qualified-source.json'
GPU_RECEIPT_SHA256 = '40dd9edba49ecdbb4558cc833b1c7f0049def6c2f8c39721186f3f881a6431aa'
READABLE_SOURCE_COMMIT = '520c5ec3186ad1bec43158833d1bf3800dbb4583'
PRIOR_READABLE_REPLAY = 'conductor/evidence/kairos-gpu-atomicity-20261201/readable-source-replay.json'
PRIOR_READABLE_REPLAY_SHA256 = '75d5815b419ed73621bfaafafe8e6e56c950c817f12323eca3048bfb1c130443'
READABLE_REPLAY = 'conductor/evidence/kairos-gpu-atomicity-20261201/url-source-replay.json'
READABLE_REPLAY_SHA256 = 'f5688cfde46d9e8c50f98dc3465e33e2daa6b88da3a3b15f4859f511fed7a817'
# Additive Linux CPU replay of the exact dependency-only source successor.
# Historical qualification bytes and their source checkpoints remain immutable.
DEPENDENCY_SOURCE_COMMIT = '6b0554b5c2a85aa54aa0b18023145c6a1e3f5de0'
DEPENDENCY_SOURCE_TREE = '9c48bac2e5e589a58333c0e9b1c7cff6ac5a570c'
DEPENDENCY_REPLAY = 'conductor/evidence/dependency-refresh-20261220/native-source-replay.json'
DEPENDENCY_REPLAY_SHA256 = 'ca6619f30614872d6815737a1d99f782d9a57a6820c7a2da98fa6a1e7410d6a1'
PRE_FIX_FIXTURE = 'crates/careops-ed/tests/fixtures/native-v2-pre-fix'
CURRENT_SOURCE_DIRS = ('crates/careops-core/src', 'crates/careops-ed/src', 'crates/careops-ed-cli/src')
CURRENT_EXTRA_SOURCES = (
    'fuzz/Cargo.toml', 'crates/careops-core/tests/allocation_kairos_conformance.rs',
    'crates/careops-ed-cli/tests/consumer_contract.rs',
    'crates/careops-ed/tests/r131_native_files.rs', 'crates/careops-ed/tests/r132_native_reader.rs',
    'crates/careops-ed/tests/r132_native_output.rs', 'requirements-native-readers.txt',
    'crates/careops-birthing-cli/requirements-reader.txt',
    f'{PRE_FIX_FIXTURE}/README.md', f'{PRE_FIX_FIXTURE}/manifest.json',
)
PROPTEST_SOURCES = tuple(sorted(set(THISERROR_SOURCES) | {
    'crates/careops-core/tests/r60_proptest_contract.rs',
    'crates/careops-core/tests/fixtures/r60-proptest-regressions.txt',
}))

SHARED_ROOT_FEATURES = {
    'default': [],
    'native-ffi-acceptance': ['dep:careops-ed', 'dep:careops-birthing-cli',
                              'dep:kairo-data-arrow', 'dep:kairo-data-ffi',
                              'dep:serde_json', 'dep:tempfile'],
}
SHARED_ROOT_TESTS = [{'name': 'r143_native_domain_ffi',
                      'path': 'tests/r143_native_domain_ffi.rs',
                      'required-features': ['native-ffi-acceptance']}]
SHARED_ROOT_DEPENDENCIES = {
    'careops-ed': {'path': 'crates/careops-ed', 'default-features': False,
                   'features': ['native-data'], 'optional': True},
    'careops-birthing-cli': {'path': 'crates/careops-birthing-cli', 'optional': True},
    'kairo-data-arrow': {'package': 'kairo-ecs-arrow',
                         'git': 'https://github.com/edithatogo/kairos.git',
                         'rev': SHARED_DATA_PROMOTION, 'version': '=0.1.0',
                         'default-features': False, 'features': ['polars-native'],
                         'optional': True},
    'kairo-data-ffi': {'package': 'kairo-ecs-arrow-ffi',
                       'git': 'https://github.com/edithatogo/kairos.git',
                       'rev': SHARED_DATA_PROMOTION, 'version': '=0.1.0',
                       'default-features': False, 'features': ['native-data'],
                       'optional': True},
    'serde_json': {'workspace': True, 'optional': True},
    'tempfile': {'version': '=3.27.0', 'optional': True},
}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def strict_equal(left, right):
    """Keep Boolean/integer types distinct in closed parsed control contracts."""
    try:
        return json.dumps(left, sort_keys=True, allow_nan=False) == json.dumps(right, sort_keys=True, allow_nan=False)
    except (TypeError, ValueError):
        return False


_BLOB_BATCH = contextvars.ContextVar('ed_compatibility_git_blob_batch', default=None)


@contextmanager
def _blob_batch(root):
    """Read Git objects afresh in one process per top-level verification."""
    root = Path(root).resolve()
    current = _BLOB_BATCH.get()
    if current is not None and current[0] == root:
        yield
        return
    try:
        with subprocess.Popen(['git', 'cat-file', '--batch'], cwd=root,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                              stderr=subprocess.DEVNULL) as process:
            token = _BLOB_BATCH.set((root, process))
            try:
                yield
            except BaseException:
                # Keep the original validation failure if cleanup also fails.
                raise
            else:
                process.stdin.close()
                if process.wait() != 0:
                    raise ValueError('required frozen source object unavailable')
            finally:
                _BLOB_BATCH.reset(token)
                if not process.stdin.closed:
                    try:
                        process.stdin.close()
                    except OSError:
                        pass
    except OSError as error:
        raise ValueError('required frozen source object unavailable') from error


def _with_blob_batch(function):
    @wraps(function)
    def wrapped(root, *args, **kwargs):
        with _blob_batch(root):
            return function(root, *args, **kwargs)
    return wrapped


def git_blob(root, commit, path):
    current = _BLOB_BATCH.get()
    if current is None or current[0] != Path(root).resolve():
        try:
            return subprocess.check_output(['git', 'show', f'{commit}:{path}'], cwd=root,
                                           stderr=subprocess.PIPE)
        except (OSError, subprocess.CalledProcessError) as error:
            raise ValueError('required frozen source object unavailable') from error
    process = current[1]
    try:
        request = f'{commit}:{path}'
        if '\n' in request or '\r' in request:
            raise ValueError('invalid frozen object request')
        process.stdin.write(request.encode('utf-8') + b'\n')
        process.stdin.flush()
        header = process.stdout.readline().decode('ascii').split()
        if len(header) != 3 or header[1] != 'blob':
            raise ValueError('missing frozen object')
        size = int(header[2])
        raw = process.stdout.read(size)
        if len(raw) != size or process.stdout.read(1) != b'\n':
            raise ValueError('malformed frozen object')
        return raw
    except (BrokenPipeError, OSError, UnicodeError, ValueError) as error:
        raise ValueError('required frozen source object unavailable') from error


def validate_receipt(receipt, bindings, reference):
    if not isinstance(receipt, dict) or type(receipt.get('schema_version')) is not int or receipt['schema_version'] != 1 or receipt.get('scope') != 'observer_capture_summary_parity_only':
        raise ValueError('unsupported compatibility receipt or scope')
    if (receipt.get('renewed_a7_acceptance') is not False
            or type(receipt.get('seed')) is not int or receipt['seed'] != 7):
        raise ValueError('receipt cannot renew historical A7 acceptance')
    if receipt.get('bindings') != bindings:
        raise ValueError('compatibility source/runtime/driver binding mismatch')
    rows = receipt.get('cases', [])
    expected = {(r['case'], r['repeat'], r['kind']): r for r in reference['measurements']}
    if not isinstance(rows, list) or len(rows) != 26 or len(expected) != 26:
        raise ValueError('all 26 frozen cases are required')
    seen = set()
    for row in rows:
        if (not isinstance(row, dict) or type(row.get('case')) is not int
                or type(row.get('repeat')) is not int or type(row.get('kind')) is not str):
            raise ValueError('invalid compatibility case identity types')
        key = (row.get('case'), row.get('repeat'), row.get('kind'))
        original = expected.get(key)
        if original is None or key in seen:
            raise ValueError('duplicate or unknown compatibility case')
        seen.add(key)
        wanted = original['repeat_summary_sha256']
        if (row.get('input_sha256') != original['input_sha256']
                or row.get('baseline_summary_sha256') != wanted
                or row.get('current_summary_sha256') != wanted
                or type(row.get('baseline_exit')) is not int or row['baseline_exit'] != 0
                or type(row.get('current_exit')) is not int or row['current_exit'] != 0):
            raise ValueError('compatibility case/input/result mismatch')


@_with_blob_batch
def verify_binding(root, join):
    root = Path(root)
    if join != json.loads(git_blob(root, JOIN_COMMIT, JOIN_PATH)):
        raise ValueError('immutable historical join changed')
    baseline = join['qualified_runtime_tree']
    baseline_hash = digest(git_blob(root, baseline, SOURCE))
    if baseline_hash != join['ed_source_sha256']:
        raise ValueError('historical join no longer binds its exact qualified source')
    current_hash = digest((root / SOURCE).read_bytes())
    try:
        receipt_bytes = (root / RECEIPT).read_bytes()
        receipt = json.loads(receipt_bytes)
    except (OSError, ValueError) as error:
        raise ValueError('changed ED source needs exact compatibility evidence') from error
    if receipt_bytes != git_blob(root, HISTORICAL_RECEIPT_COMMIT, RECEIPT):
        raise ValueError('immutable historical compatibility receipt changed')
    reference_bytes = (root / REFERENCE).read_bytes()
    if reference_bytes != git_blob(root, baseline, REFERENCE):
        raise ValueError('frozen analytical reference drift')
    drivers = {p: digest((root / p).read_bytes()) for p in DRIVERS}
    if any(drivers[p] != digest(git_blob(root, baseline, p)) for p in DRIVERS):
        raise ValueError('frozen compatibility driver/input drift')
    runtime = subprocess.check_output(['git', '-C', str(root / 'libs/kairos'),
                                       'rev-parse', 'HEAD'], text=True).strip()
    manifest = tomllib.loads((root / 'crates/careops-ed/Cargo.toml').read_text())
    deps = manifest['dependencies']
    bindings = {
        'baseline_commit': baseline, 'baseline_source_sha256': baseline_hash,
        'current_source_sha256': current_hash, 'source_path': SOURCE,
        'runtime_commit': runtime, 'data_commit': deps['kairo-ecs-arrow']['rev'],
        'polars_commit': deps['polars']['rev'], 'driver_sha256': drivers,
        'reference_sha256': digest(reference_bytes),
    }
    if runtime in (CURRENT_RUNTIME, GPU_RUNTIME):
        verify_current_runtime_successor(root, join, bindings, json.loads(reference_bytes))
        return
    if runtime != join['kairos_runtime']:
        raise ValueError('compatibility changes the qualified runtime boundary')
    if current_hash == baseline_hash and bindings['data_commit'] == join['native_data_component']:
        return
    reference = json.loads(reference_bytes)
    historical_bindings = dict(bindings, data_commit=join['native_data_component'])
    # The accepted original receipt is checked independently, never rewritten to
    # inherit a new data revision. Existing frozen source/driver constraints stay.
    validate_receipt(receipt, historical_bindings, reference)
    if bindings['data_commit'] == join['native_data_component']:
        return
    if bindings['data_commit'] == SHARED_DATA_PROMOTION:
        verify_shared_promotion(root, join, bindings, reference)
        return
    if bindings['data_commit'] != DATA_PROMOTION:
        raise ValueError('unqualified data source revision')
    expected = {
        'from_data_commit': join['native_data_component'],
        'to_data_commit': DATA_PROMOTION,
        'runtime_commit': runtime, 'polars_commit': bindings['polars_commit'],
        'current_source_sha256': current_hash,
        'lock_sha256': digest(git_blob(root, DATA_RECEIPT_COMMIT, 'Cargo.lock')),
        'ed_manifest_sha256': digest(git_blob(root, DATA_RECEIPT_COMMIT, 'crates/careops-ed/Cargo.toml')),
        'historical_receipt_sha256': digest(receipt_bytes),
        'historical_join_sha256': digest(git_blob(root, JOIN_COMMIT, JOIN_PATH)),
        'reference_sha256': digest(reference_bytes), 'driver_sha256': drivers,
    }
    try:
        data_bytes = (root / DATA_RECEIPT).read_bytes()
        data_receipt = json.loads(data_bytes)
    except (OSError, ValueError) as error:
        raise ValueError('data promotion needs exact compatibility evidence') from error
    if data_bytes != git_blob(root, DATA_RECEIPT_COMMIT, DATA_RECEIPT):
        raise ValueError('immutable data compatibility receipt changed')
    validate_data_receipt(data_receipt, expected, bindings, reference)
    lock_bytes = (root / 'Cargo.lock').read_bytes()
    manifest_bytes = (root / 'crates/careops-ed/Cargo.toml').read_bytes()
    if (digest(lock_bytes) == expected['lock_sha256']
            and digest(manifest_bytes) == expected['ed_manifest_sha256']):
        return
    validate_metadata_edges(root, lock_bytes, manifest_bytes)
    native_expected = native_bindings(root, data_bytes)
    try:
        native_bytes = (root / NATIVE_RECEIPT).read_bytes()
        native_receipt = json.loads(native_bytes)
    except (OSError, ValueError) as error:
        raise ValueError('data promotion scope or exact binding mismatch: native wire dependencies need exact compatibility evidence') from error
    if native_bytes != git_blob(root, NATIVE_RECEIPT_COMMIT, NATIVE_RECEIPT):
        raise ValueError('immutable native wire compatibility receipt changed')
    historical_native = copy.deepcopy(native_expected)
    historical_native['source_sha256'] = {p:digest(git_blob(root,NATIVE_RECEIPT_COMMIT,p)) for p in NATIVE_SOURCES}
    validate_native_receipt(native_receipt, historical_native, bindings, reference)
    if strict_equal(native_expected, historical_native):
        return
    formatting_changed = False
    for path in NATIVE_SOURCES:
        if path not in CLI_SOURCES and native_expected['source_sha256'][path] != historical_native['source_sha256'][path]:
            if path == 'crates/careops-ed/src/native_reader.rs' and native_expected['source_sha256'][path] == FORMATTED_READER_SHA:
                formatting_changed = True
            else:
                raise ValueError('unqualified native reader/output source change outside CLI cutover')
    try:
        cli_receipt = json.loads((root / CLI_RECEIPT).read_text())
    except (OSError, ValueError) as error:
        raise ValueError('native CLI cutover needs exact compatibility evidence') from error
    validate_cli_receipt(cli_receipt,cli_bindings(root,native_bytes),bindings,reference)
    if formatting_changed:
        try:
            format_receipt = json.loads((root / FORMAT_RECEIPT).read_text())
        except (OSError, ValueError) as error:
            raise ValueError('formatted native reader needs exact compatibility evidence') from error
        validate_native_receipt(format_receipt, native_expected, bindings, reference)



def validate_data_receipt(receipt, expected, bindings, reference):
    if (not isinstance(receipt, dict)
            or type(receipt.get('schema_version')) is not int or receipt['schema_version'] != 1
            or receipt.get('scope') != 'data_source_summary_parity_only'
            or receipt.get('renewed_a7_acceptance') is not False
            or receipt.get('promotion_bindings') != expected):
        raise ValueError('data promotion scope or exact binding mismatch')
    validate_receipt(receipt.get('summary_compatibility'), bindings, reference)


def validate_metadata_edges(root, lock_bytes, manifest_bytes):
    """Permit exactly two metadata interfaces already in the qualified closure."""
    old_manifest = tomllib.loads(git_blob(root, DATA_RECEIPT_COMMIT,
                                        'crates/careops-ed/Cargo.toml').decode())
    expected_manifest = copy.deepcopy(old_manifest)
    expected_manifest['dependencies'].update(copy.deepcopy(METADATA_EDGES))
    expected_manifest['features']['native-data'].extend('dep:' + name for name in METADATA_EDGES)
    expected_lock = tomllib.loads(git_blob(root, DATA_RECEIPT_COMMIT, 'Cargo.lock').decode())
    ed = [p for p in expected_lock['package'] if p['name'] == 'careops-ed']
    if len(ed) != 1:
        raise ValueError('qualified lock has no unique ED package')
    ed[0]['dependencies'] = sorted(ed[0]['dependencies'] + list(METADATA_EDGES))
    try:
        actual_manifest = tomllib.loads(manifest_bytes.decode())
        actual_lock = tomllib.loads(lock_bytes.decode())
        # Canonical JSON keeps TOML integer and Boolean types distinct.
        matched = strict_equal(actual_manifest, expected_manifest) and strict_equal(actual_lock, expected_lock)
    except (TypeError, ValueError, UnicodeError) as error:
        raise ValueError('data promotion scope or exact binding mismatch: malformed metadata profile') from error
    if not matched:
        raise ValueError('data promotion scope or exact binding mismatch: unknown metadata dependency profile')


def validate_sha2_successor_manifest(old_manifest, manifest, old_lock, lock):
    """Only the qualified normal sha2 workspace edge; no other graph drift."""
    try:
        expected = tomllib.loads(old_manifest.decode())
        expected['dependencies']['sha2'] = {'workspace': True}
        actual = tomllib.loads(manifest.decode())
    except (TypeError, ValueError, UnicodeError, KeyError) as error:
        raise ValueError('SHA2 successor manifest is malformed') from error
    if lock != old_lock or not strict_equal(actual, expected):
        raise ValueError('SHA2 successor permits only the exact normal workspace edge')


def native_bindings(root, data_bytes):
    return {
        'data_receipt_commit': DATA_RECEIPT_COMMIT,
        'data_receipt_sha256': digest(data_bytes),
        'lock_sha256': digest((root / 'Cargo.lock').read_bytes()),
        'ed_manifest_sha256': digest((root / 'crates/careops-ed/Cargo.toml').read_bytes()),
        'metadata_edges': copy.deepcopy(METADATA_EDGES),
        'source_sha256': {p: digest((root / p).read_bytes()) for p in NATIVE_SOURCES},
    }


def validate_native_receipt(receipt, expected, bindings, reference):
    if (not isinstance(receipt, dict)
            or type(receipt.get('schema_version')) is not int or receipt['schema_version'] != 1
            or receipt.get('scope') != 'native_wire_dependencies_summary_parity_only'
            or receipt.get('renewed_a7_acceptance') is not False
            or not strict_equal(receipt.get('native_bindings'), expected)):
        raise ValueError('data promotion scope or exact binding mismatch: native wire receipt')
    validate_receipt(receipt.get('summary_compatibility'), bindings, reference)


def cli_bindings(root, native_bytes):
    return {
        'native_receipt_commit':NATIVE_RECEIPT_COMMIT,
        'native_receipt_sha256':digest(native_bytes),
        'lock_sha256':digest((root/'Cargo.lock').read_bytes()),
        'ed_manifest_sha256':digest((root/'crates/careops-ed/Cargo.toml').read_bytes()),
        'cli_manifest_sha256':digest((root/'crates/careops-ed-cli/Cargo.toml').read_bytes()),
        'source_sha256':{p:digest((root/p).read_bytes()) for p in CLI_SOURCES},
        'native_driver_sha256':{p:digest((root/p).read_bytes()) for p in CLI_DRIVERS},
        'driver_protocol':'careops.ed.native-benchmark.v1',
        'process_protocol':'careops.ed.native-benchmark-process.v1',
    }


def validate_cli_receipt(receipt, expected, bindings, reference):
    if (not isinstance(receipt,dict)
            or type(receipt.get('schema_version')) is not int or receipt['schema_version'] != 1
            or receipt.get('scope') != 'native_cli_cutover_summary_parity_only'
            or receipt.get('renewed_a7_acceptance') is not False
            or not strict_equal(receipt.get('cli_bindings'),expected)):
        raise ValueError('native CLI cutover scope or exact binding mismatch')
    summary=receipt.get('summary_compatibility')
    if not isinstance(summary,dict) or not isinstance(summary.get('cases'),list):
        raise ValueError('native CLI cutover needs typed case evidence')
    for case in summary['cases']:
        if (not isinstance(case,dict) or type(case.get('case')) is not int
                or type(case.get('repeat')) is not int or type(case.get('kind')) is not str):
            raise ValueError('native CLI cutover case identity must preserve exact types')
    validate_receipt(summary,bindings,reference)


def _anchored_receipt(root, path, commit, missing_message, changed_message):
    try:
        raw = (Path(root) / path).read_bytes()
        receipt = json.loads(raw)
    except (OSError, ValueError) as error:
        raise ValueError(missing_message) from error
    if raw != git_blob(root, commit, path):
        raise ValueError(changed_message)
    return raw, receipt


def _historical_summary_bindings(root, commit, data_commit, join, reference):
    """Original Git snapshot, never the new lock, source or data revision."""
    baseline = join['qualified_runtime_tree']
    manifest = tomllib.loads(git_blob(root, commit, 'crates/careops-ed/Cargo.toml').decode())
    return {
        'baseline_commit': baseline,
        'baseline_source_sha256': digest(git_blob(root, baseline, SOURCE)),
        'current_source_sha256': digest(git_blob(root, commit, SOURCE)),
        'source_path': SOURCE, 'runtime_commit': join['kairos_runtime'],
        'data_commit': data_commit,
        'polars_commit': manifest['dependencies']['polars']['rev'],
        'driver_sha256': {p: digest(git_blob(root, baseline, p)) for p in DRIVERS},
        'reference_sha256': digest(git_blob(root, baseline, REFERENCE)),
    }


def _native_bindings_at(root, commit, data_bytes):
    return {
        'data_receipt_commit': DATA_RECEIPT_COMMIT,
        'data_receipt_sha256': digest(data_bytes),
        'lock_sha256': digest(git_blob(root, commit, 'Cargo.lock')),
        'ed_manifest_sha256': digest(git_blob(root, commit, 'crates/careops-ed/Cargo.toml')),
        'metadata_edges': copy.deepcopy(METADATA_EDGES),
        'source_sha256': {p: digest(git_blob(root, commit, p)) for p in NATIVE_SOURCES},
    }


def _cli_bindings_at(root, commit, native_bytes):
    return {
        'native_receipt_commit': NATIVE_RECEIPT_COMMIT,
        'native_receipt_sha256': digest(native_bytes),
        'lock_sha256': digest(git_blob(root, commit, 'Cargo.lock')),
        'ed_manifest_sha256': digest(git_blob(root, commit, 'crates/careops-ed/Cargo.toml')),
        'cli_manifest_sha256': digest(git_blob(root, commit, 'crates/careops-ed-cli/Cargo.toml')),
        'source_sha256': {p: digest(git_blob(root, commit, p)) for p in CLI_SOURCES},
        'native_driver_sha256': {p: digest(git_blob(root, commit, p)) for p in CLI_DRIVERS},
        'driver_protocol': 'careops.ed.native-benchmark.v1',
        'process_protocol': 'careops.ed.native-benchmark-process.v1',
    }


def validate_shared_history(root, join, reference):
    """Validate every old receipt at its original accepted Git/source profile."""
    observer_bytes, observer = _anchored_receipt(
        root, RECEIPT, HISTORICAL_RECEIPT_COMMIT,
        'changed ED source needs exact compatibility evidence',
        'immutable historical compatibility receipt changed')
    validate_receipt(observer, _historical_summary_bindings(
        root, HISTORICAL_RECEIPT_COMMIT, join['native_data_component'], join, reference), reference)
    data_bytes, data = _anchored_receipt(
        root, DATA_RECEIPT, DATA_RECEIPT_COMMIT,
        'data promotion needs exact compatibility evidence',
        'immutable data compatibility receipt changed')
    data_summary = _historical_summary_bindings(root, DATA_RECEIPT_COMMIT, DATA_PROMOTION, join, reference)
    expected_data = {
        'from_data_commit': join['native_data_component'], 'to_data_commit': DATA_PROMOTION,
        'runtime_commit': join['kairos_runtime'], 'polars_commit': data_summary['polars_commit'],
        'current_source_sha256': data_summary['current_source_sha256'],
        'lock_sha256': digest(git_blob(root, DATA_RECEIPT_COMMIT, 'Cargo.lock')),
        'ed_manifest_sha256': digest(git_blob(root, DATA_RECEIPT_COMMIT, 'crates/careops-ed/Cargo.toml')),
        'historical_receipt_sha256': digest(observer_bytes),
        'historical_join_sha256': digest(git_blob(root, JOIN_COMMIT, JOIN_PATH)),
        'reference_sha256': data_summary['reference_sha256'],
        'driver_sha256': data_summary['driver_sha256'],
    }
    validate_data_receipt(data, expected_data, data_summary, reference)
    # The old metadata profile is qualified ONLY against its old snapshot.
    validate_metadata_edges(root, git_blob(root, NATIVE_RECEIPT_COMMIT, 'Cargo.lock'),
                            git_blob(root, NATIVE_RECEIPT_COMMIT, 'crates/careops-ed/Cargo.toml'))
    native_bytes, native = _anchored_receipt(
        root, NATIVE_RECEIPT, NATIVE_RECEIPT_COMMIT,
        'native wire dependencies need exact compatibility evidence',
        'immutable native wire compatibility receipt changed')
    validate_native_receipt(native, _native_bindings_at(root, NATIVE_RECEIPT_COMMIT, data_bytes),
                            _historical_summary_bindings(root, NATIVE_RECEIPT_COMMIT, DATA_PROMOTION, join, reference), reference)
    cli_bytes, cli = _anchored_receipt(
        root, CLI_RECEIPT, CLI_RECEIPT_COMMIT,
        'native CLI cutover needs exact compatibility evidence',
        'immutable native CLI compatibility receipt changed')
    validate_cli_receipt(cli, _cli_bindings_at(root, CLI_RECEIPT_COMMIT, native_bytes),
                         _historical_summary_bindings(root, CLI_RECEIPT_COMMIT, DATA_PROMOTION, join, reference), reference)
    format_bytes, formatted = _anchored_receipt(
        root, FORMAT_RECEIPT, FORMAT_RECEIPT_COMMIT,
        'formatted native reader needs exact compatibility evidence',
        'immutable formatted native reader compatibility receipt changed')
    expected_format = _native_bindings_at(root, FORMAT_RECEIPT_COMMIT, data_bytes)
    if expected_format['source_sha256']['crates/careops-ed/src/native_reader.rs'] != FORMATTED_READER_SHA:
        raise ValueError('unqualified native reader formatted historical profile')
    validate_native_receipt(formatted, expected_format,
                            _historical_summary_bindings(root, FORMAT_RECEIPT_COMMIT, DATA_PROMOTION, join, reference), reference)
    return {
        RECEIPT: {'commit': HISTORICAL_RECEIPT_COMMIT, 'sha256': digest(observer_bytes)},
        DATA_RECEIPT: {'commit': DATA_RECEIPT_COMMIT, 'sha256': digest(data_bytes)},
        NATIVE_RECEIPT: {'commit': NATIVE_RECEIPT_COMMIT, 'sha256': digest(native_bytes)},
        CLI_RECEIPT: {'commit': CLI_RECEIPT_COMMIT, 'sha256': digest(cli_bytes)},
        FORMAT_RECEIPT: {'commit': FORMAT_RECEIPT_COMMIT, 'sha256': digest(format_bytes)},
    }


def validate_shared_root_manifest(manifest):
    if (not strict_equal(manifest.get('features'), SHARED_ROOT_FEATURES)
            or not strict_equal(manifest.get('test'), SHARED_ROOT_TESTS)
            or not strict_equal(manifest.get('dependencies'), SHARED_ROOT_DEPENDENCIES)):
        raise ValueError('data promotion scope or exact binding mismatch: shared root feature/dependency/test profile')


def shared_bindings(root, commit=None):
    """Receipt generator: current bytes before commit; verifier: immutable first commit.

    The returned object deliberately omits that commit ID, so the first receipt
    has no self-hash/self-commit dependency. The second guard commit supplies its
    known immutable anchor. No receipt is generated or accepted by this helper.
    """
    root = Path(root)
    read = (lambda path: (root / path).read_bytes()) if commit is None else (lambda path: git_blob(root, commit, path))
    manifest = tomllib.loads(read('Cargo.toml').decode())
    validate_shared_root_manifest(manifest)
    return {
        'from_data_commit': DATA_PROMOTION, 'to_data_commit': SHARED_DATA_PROMOTION,
        'runtime_commit': SHARED_RUNTIME, 'polars_commit': SHARED_POLARS,
        'source_sha256': {p: digest(read(p)) for p in SHARED_SOURCES},
        'root_features': copy.deepcopy(SHARED_ROOT_FEATURES),
        'root_test_targets': copy.deepcopy(SHARED_ROOT_TESTS),
        'root_optional_dependencies': copy.deepcopy(SHARED_ROOT_DEPENDENCIES),
        'historical_receipts': {
            path: {'commit': anchor, 'sha256': digest(git_blob(root, anchor, path))}
            for path, anchor in [
                (RECEIPT, HISTORICAL_RECEIPT_COMMIT), (DATA_RECEIPT, DATA_RECEIPT_COMMIT),
                (NATIVE_RECEIPT, NATIVE_RECEIPT_COMMIT), (CLI_RECEIPT, CLI_RECEIPT_COMMIT),
                (FORMAT_RECEIPT, FORMAT_RECEIPT_COMMIT)]
        },
    }


def validate_shared_receipt(receipt, expected, bindings, reference):
    if (not isinstance(receipt, dict)
            or set(receipt) != {'schema_version', 'scope', 'renewed_a7_acceptance',
                                'promotion_bindings', 'summary_compatibility'}
            or type(receipt.get('schema_version')) is not int or receipt['schema_version'] != 1
            or receipt.get('scope') != 'shared_trusted_import_data_source_summary_parity_only'
            or receipt.get('renewed_a7_acceptance') is not False
            or not strict_equal(receipt.get('promotion_bindings'), expected)):
        raise ValueError('data promotion scope or exact binding mismatch: shared trusted import receipt')
    if (bindings.get('data_commit') != SHARED_DATA_PROMOTION
            or bindings.get('runtime_commit') != SHARED_RUNTIME
            or bindings.get('polars_commit') != SHARED_POLARS):
        raise ValueError('unqualified shared trusted import source/runtime/data profile')
    validate_receipt(receipt.get('summary_compatibility'), bindings, reference)


def sha2_source_bindings(root, commit=None):
    read = (lambda p: (Path(root) / p).read_bytes()) if commit is None else (lambda p: git_blob(root, commit, p))
    return [{'path': p, 'sha256': digest(read(p))} for p in SHA2_SOURCES]


@_with_blob_batch
def verify_sha2_successor(root, original, current, *, source_checkpoint=None):
    """An independently qualified, immutable successor; unknown drift still fails."""
    if source_checkpoint is not None and source_checkpoint != SHA2_QUALIFICATION_COMMIT:
        raise ValueError('unsupported historical SHA2 source checkpoint')
    _, receipt = _anchored_receipt(
        root, SHA2_RECEIPT, SHA2_QUALIFICATION_COMMIT,
        'SHA2 successor needs exact compatibility evidence',
        'immutable SHA2 successor compatibility receipt changed')
    expected = shared_bindings(root, SHA2_QUALIFICATION_COMMIT)
    # Every old source/profile binding except the one qualified manifest survives.
    before, after = copy.deepcopy(original), copy.deepcopy(expected)
    for value in (before, after):
        del value['source_sha256']['crates/careops-ed/Cargo.toml']
    validate_sha2_successor_manifest(
        git_blob(root, SHARED_QUALIFICATION_COMMIT, 'crates/careops-ed/Cargo.toml'),
        git_blob(root, SHA2_QUALIFICATION_COMMIT, 'crates/careops-ed/Cargo.toml'),
        git_blob(root, SHARED_QUALIFICATION_COMMIT, 'Cargo.lock'),
        git_blob(root, SHA2_QUALIFICATION_COMMIT, 'Cargo.lock'))
    sources = sha2_source_bindings(root, SHA2_QUALIFICATION_COMMIT)
    if (not strict_equal(before, after) or not strict_equal(current, expected)
            or not strict_equal(sha2_source_bindings(root, source_checkpoint), sources)):
        raise ValueError('data promotion scope or exact binding mismatch: SHA2 successor source/profile')
    if (not isinstance(receipt, dict)
            or type(receipt.get('schema_version')) is not int or receipt['schema_version'] != 1
            or receipt.get('scope') != 'sha2_normal_edge_digest_parity_only'
            or receipt.get('renewed_a7_acceptance') is not False
            or not strict_equal(receipt.get('shared_bindings'), expected)
            or not strict_equal(receipt.get('source_bindings'), sources)):
        raise ValueError('data promotion scope or exact binding mismatch: SHA2 successor receipt')


def tempfile_source_bindings(root, commit=None):
    read = (lambda p: (Path(root) / p).read_bytes()) if commit is None else (lambda p: git_blob(root, commit, p))
    return [{'path': p, 'sha256': digest(read(p))} for p in TEMPFILE_SOURCES]


def validate_tempfile_successor_profile(old_manifests, manifests, old_lock, lock):
    """Exactly three named edges and two workspace rows; no registry/other drift."""
    try:
        expected = {p: tomllib.loads(old_manifests[p].decode()) for p in TEMPFILE_MANIFESTS}
        actual = {p: tomllib.loads(manifests[p].decode()) for p in TEMPFILE_MANIFESTS}
        expected[TEMPFILE_MANIFESTS[0]]['dependencies']['tempfile'] = '=3.27.0'
        for path in TEMPFILE_MANIFESTS[1:]:
            expected[path]['dev-dependencies'] = {'tempfile': '=3.27.0'}
        expected_lock = tomllib.loads(old_lock.decode())
        for name in ('careops-core', 'careops-ed-cli'):
            nodes = [p for p in expected_lock['package'] if p['name'] == name]
            if len(nodes) != 1:
                raise ValueError('nonunique workspace node')
            nodes[0]['dependencies'] = sorted(nodes[0]['dependencies'] + ['tempfile'])
        actual_lock = tomllib.loads(lock.decode())
    except (TypeError, ValueError, UnicodeError, KeyError) as error:
        raise ValueError('Tempfile successor profile is malformed') from error
    if not strict_equal(actual, expected) or not strict_equal(actual_lock, expected_lock):
        raise ValueError('Tempfile successor permits only exact dependency edges/workspace lock rows')


@_with_blob_batch
def verify_tempfile_successor(root, original, current, *, source_checkpoint=None):
    """Retain every earlier oracle and accept only this immutable successor."""
    if source_checkpoint is not None and source_checkpoint != TEMPFILE_QUALIFICATION_COMMIT:
        raise ValueError('unsupported historical Tempfile source checkpoint')
    sha2_profile = shared_bindings(root, SHA2_QUALIFICATION_COMMIT)
    verify_sha2_successor(root, original, sha2_profile,
                          source_checkpoint=SHA2_QUALIFICATION_COMMIT if source_checkpoint is not None else None)
    if not strict_equal(shared_bindings(root, TEMPFILE_BASE_COMMIT), sha2_profile):
        raise ValueError('Tempfile base differs from the qualified SHA2 profile')
    initial_raw, initial = _anchored_receipt(
        root, TEMPFILE_INITIAL_RECEIPT, TEMPFILE_INITIAL_COMMIT,
        'Tempfile initial checkpoint needs exact compatibility evidence',
        'immutable Tempfile initial compatibility receipt changed')
    _, receipt = _anchored_receipt(
        root, TEMPFILE_RECEIPT, TEMPFILE_QUALIFICATION_COMMIT,
        'Tempfile successor needs exact compatibility evidence',
        'immutable Tempfile successor compatibility receipt changed')
    expected = shared_bindings(root, TEMPFILE_QUALIFICATION_COMMIT)
    before, after = copy.deepcopy(sha2_profile), copy.deepcopy(expected)
    for profile in (before, after):
        for path in ('Cargo.lock', 'crates/careops-ed/Cargo.toml'):
            del profile['source_sha256'][path]
    validate_tempfile_successor_profile(
        {p: git_blob(root, TEMPFILE_BASE_COMMIT, p) for p in TEMPFILE_MANIFESTS},
        {p: git_blob(root, TEMPFILE_QUALIFICATION_COMMIT, p) for p in TEMPFILE_MANIFESTS},
        git_blob(root, TEMPFILE_BASE_COMMIT, 'Cargo.lock'),
        git_blob(root, TEMPFILE_QUALIFICATION_COMMIT, 'Cargo.lock'))
    sources = tempfile_source_bindings(root, TEMPFILE_QUALIFICATION_COMMIT)
    if (not strict_equal(before, after) or not strict_equal(current, expected)
            or not strict_equal(tempfile_source_bindings(root, source_checkpoint), sources)):
        raise ValueError('data promotion scope or exact binding mismatch: Tempfile successor source/profile')
    fields = {'schema_version', 'scope', 'renewed_a7_acceptance', 'base_commit',
              'shared_bindings', 'source_bindings', 'local_results', 'compatibility',
              'build', 'cross_build', 'graph', 'maintenance', 'logs', 'source_review', 'remaining'}
    local = {'core': 157, 'affected_ED': 38, 'distinct_CLI': 24, 'original_artifact_consume': 1,
             'candidate_artifact_produce': 1, 'ignored': 0}
    if (not isinstance(receipt, dict) or set(receipt) != fields
            or type(receipt.get('schema_version')) is not int or receipt['schema_version'] != 1
            or receipt.get('scope') != 'tempfile_core_staging_and_test_ownership_only'
            or receipt.get('renewed_a7_acceptance') is not False
            or receipt.get('base_commit') != TEMPFILE_BASE_COMMIT
            or not strict_equal(receipt.get('shared_bindings'), expected)
            or not strict_equal(receipt.get('source_bindings'), sources)
            or not strict_equal(receipt.get('local_results'), local)):
        raise ValueError('data promotion scope or exact binding mismatch: Tempfile successor receipt')
    review = receipt.get('source_review')
    fix = review.get('review_fix') if isinstance(review, dict) else None
    changed_tests = ['crates/careops-core/tests/experiment_runner_contract.rs',
                     'crates/careops-ed/tests/ed_ward_community_composition.rs']
    if (not isinstance(initial, dict) or not isinstance(fix, dict)
            or fix.get('prior_checkpoint') != TEMPFILE_INITIAL_COMMIT
            or fix.get('prior_receipt') != TEMPFILE_INITIAL_RECEIPT
            or fix.get('prior_receipt_sha256') != digest(initial_raw)
            or not strict_equal(fix.get('changed_test_paths'), changed_tests)
            or not strict_equal(initial.get('shared_bindings'), expected)
            or not strict_equal([b for b in initial.get('source_bindings', []) if b['path'] not in changed_tests],
                                [b for b in sources if b['path'] not in changed_tests])):
        raise ValueError('Tempfile review fix cannot inherit unknown production/profile changes')
    compatibility = receipt.get('compatibility')
    if (not isinstance(compatibility, dict) or type(compatibility.get('cases')) is not int
            or compatibility['cases'] != 26
            or compatibility.get('all_input_and_summary_hashes_equal') is not True):
        raise ValueError('Tempfile successor needs all 26 frozen compatibility cases')


def thiserror_source_bindings(root, commit=None):
    read = (lambda p: (Path(root) / p).read_bytes()) if commit is None else (lambda p: git_blob(root, commit, p))
    return [{'path': p, 'sha256': digest(read(p))} for p in THISERROR_SOURCES]


def validate_thiserror_successor_profile(old_manifests, manifests, old_lock, lock,
                                        old_fuzz, fuzz, qualification):
    """Closed whole-object projection; preserve the separately qualified fuzz Syn."""
    try:
        expected = {p: tomllib.loads(b.decode()) for p, b in old_manifests.items()}
        actual = {p: tomllib.loads(b.decode()) for p, b in manifests.items()}
        for value in expected.values():
            value['dependencies']['thiserror'] = '=2.0.21'
        def projected(raw, added=()):
            value = tomllib.loads(raw.decode())
            for name in ('careops-core', 'careops-ed'):
                nodes = [p for p in value['package'] if p['name'] == name]
                if len(nodes) != 1:
                    raise ValueError('nonunique workspace node')
                nodes[0]['dependencies'] = sorted(nodes[0]['dependencies'] + ['thiserror'])
            value['package'].extend(copy.deepcopy(added))
            if added:
                value['package'].sort(key=lambda p: (p['name'], p['version'], p.get('source', '')))
            return value
        expected_lock = projected(old_lock)
        actual_lock = tomllib.loads(lock.decode())
        expected_fuzz = projected(old_fuzz, qualification['graph']['fuzz']['added_packages'])
        actual_fuzz = tomllib.loads(fuzz.decode())
    except (TypeError, ValueError, UnicodeError, KeyError) as error:
        raise ValueError('thiserror successor profile is malformed') from error
    if (not strict_equal(actual, expected) or not strict_equal(actual_lock, expected_lock)
            or not strict_equal(actual_fuzz, expected_fuzz)
            or digest(fuzz) != qualification['graph']['fuzz']['projected_lock_sha256']):
        raise ValueError('thiserror successor permits only qualified edges and root/fuzz lock rows')


@_with_blob_batch
def verify_thiserror_successor(root, original, current, *, source_checkpoint=None):
    """Contract checkpoint only; does not assert renewed application acceptance."""
    if source_checkpoint is not None and source_checkpoint != THISERROR_QUALIFICATION_COMMIT:
        raise ValueError('unsupported historical thiserror source checkpoint')
    read = (lambda p: (Path(root) / p).read_bytes()) if source_checkpoint is None else (lambda p: git_blob(root, source_checkpoint, p))
    if source_checkpoint is None:
        verify_sha2_successor(root, original, shared_bindings(root, SHA2_QUALIFICATION_COMMIT))
    previous = shared_bindings(root, TEMPFILE_QUALIFICATION_COMMIT)
    verify_tempfile_successor(root, original, previous,
                              source_checkpoint=TEMPFILE_QUALIFICATION_COMMIT)
    qualification_raw, qualification = _anchored_receipt(
        root, THISERROR_QUALIFICATION, THISERROR_BASE_COMMIT,
        'thiserror qualification required', 'immutable thiserror qualification changed')
    _, receipt = _anchored_receipt(
        root, THISERROR_RECEIPT, THISERROR_QUALIFICATION_COMMIT,
        'thiserror source checkpoint required', 'immutable thiserror source checkpoint changed')
    expected = shared_bindings(root, THISERROR_QUALIFICATION_COMMIT)
    sources = thiserror_source_bindings(root, THISERROR_QUALIFICATION_COMMIT)
    before, after = copy.deepcopy(previous), copy.deepcopy(expected)
    for profile in (before, after):
        for path in ('Cargo.lock', 'crates/careops-ed/Cargo.toml'):
            del profile['source_sha256'][path]
    if not strict_equal(before, after):
        raise ValueError('data promotion scope or exact binding mismatch: thiserror shared history')
    changed = {'Cargo.lock', 'crates/careops-core/Cargo.toml', 'crates/careops-ed/Cargo.toml'}
    old_sources = tempfile_source_bindings(root, TEMPFILE_QUALIFICATION_COMMIT)
    current_sources = thiserror_source_bindings(root, source_checkpoint)
    retained = {b['path']: b['sha256'] for b in current_sources}
    candidate = qualification['build_identity']['candidate_source_bindings']
    if (not strict_equal(current, expected) or not strict_equal(current_sources, sources)
            or any(retained[b['path']] != b['sha256'] for b in old_sources if b['path'] not in changed)
            or set(b['path'] for b in candidate) != set(THISERROR_ERROR_SOURCES)
            or any(retained[b['path']] != b['sha256'] for b in candidate)):
        raise ValueError('data promotion scope or exact binding mismatch: thiserror source/profile')
    paths = ('crates/careops-core/Cargo.toml', 'crates/careops-ed/Cargo.toml')
    validate_thiserror_successor_profile(
        {p: git_blob(root, THISERROR_BASE_COMMIT, p) for p in paths},
        {p: read(p) for p in paths},
        git_blob(root, THISERROR_BASE_COMMIT, 'Cargo.lock'), read('Cargo.lock'),
        git_blob(root, THISERROR_BASE_COMMIT, 'fuzz/Cargo.lock'), read('fuzz/Cargo.lock'),
        qualification)
    if (not isinstance(receipt, dict) or type(receipt.get('schema_version')) is not int
            or receipt['schema_version'] != 1 or receipt.get('scope') != 'thiserror_eight_error_declarations_only'
            or receipt.get('renewed_a7_acceptance') is not False
            or receipt.get('base_commit') != THISERROR_BASE_COMMIT
            or not strict_equal(receipt.get('shared_bindings'), expected)
            or not strict_equal(receipt.get('source_bindings'), sources)
            or receipt.get('qualification') != {'commit': THISERROR_BASE_COMMIT,
                'path': THISERROR_QUALIFICATION, 'sha256': digest(qualification_raw)}):
        raise ValueError('data promotion scope or exact binding mismatch: thiserror receipt')
    for commit_key, path_key, hash_key in (
            ('initial_commit', 'initial_receipt', 'initial_receipt_sha256'),
            ('review_fix_commit', 'review_fix_receipt', 'review_fix_receipt_sha256')):
        evidence = receipt['tests_first']
        raw, _ = _anchored_receipt(root, evidence[path_key], evidence[commit_key],
                                   'thiserror tests-first receipt required', 'immutable thiserror tests-first receipt changed')
        if digest(raw) != evidence[hash_key]:
            raise ValueError('thiserror tests-first receipt hash mismatch')


def proptest_source_bindings(root, commit=None):
    read = (lambda p: (Path(root) / p).read_bytes()) if commit is None else (lambda p: git_blob(root, commit, p))
    return [{'path': p, 'sha256': digest(read(p))} for p in PROPTEST_SOURCES]


def validate_proptest_successor_profile(old_manifest, manifest, lock, qualification):
    """One dev edge and the exact prequalified whole lock, never a version waiver."""
    try:
        expected = tomllib.loads(old_manifest.decode())
        expected['dev-dependencies']['proptest'] = {
            'version': '=1.12.0', 'default-features': False, 'features': ['std']}
        actual = tomllib.loads(manifest.decode())
        # Parse before comparing the immutable complete-byte projection.
        tomllib.loads(lock.decode())
        lock_hash = qualification['graph']['projected_lock_sha256']
    except (TypeError, ValueError, UnicodeError, KeyError) as error:
        raise ValueError('proptest successor profile is malformed') from error
    if not strict_equal(actual, expected) or digest(lock) != lock_hash:
        raise ValueError('data promotion scope or exact binding mismatch: proptest successor permits only qualified dev edge and exact root lock')


@_with_blob_batch
def verify_proptest_successor(root, original, current, *, source_checkpoint=None):
    """Bounded dev successor; all prior immutable checkpoints survive."""
    if source_checkpoint is not None and source_checkpoint != PROPTEST_QUALIFICATION_COMMIT:
        raise ValueError('unsupported historical proptest source checkpoint')
    read = (lambda p: (Path(root) / p).read_bytes()) if source_checkpoint is None else (lambda p: git_blob(root, source_checkpoint, p))
    if source_checkpoint is None:
        verify_sha2_successor(root, original, shared_bindings(root, SHA2_QUALIFICATION_COMMIT))
    previous = shared_bindings(root, THISERROR_QUALIFICATION_COMMIT)
    verify_thiserror_successor(root, original, previous,
                               source_checkpoint=THISERROR_QUALIFICATION_COMMIT)
    qraw, qualification = _anchored_receipt(
        root, PROPTEST_QUALIFICATION, PROPTEST_BASE_COMMIT,
        'proptest qualification required', 'immutable proptest qualification changed')
    _, receipt = _anchored_receipt(
        root, PROPTEST_RECEIPT, PROPTEST_QUALIFICATION_COMMIT,
        'proptest source checkpoint required', 'immutable proptest source checkpoint changed')
    expected = shared_bindings(root, PROPTEST_QUALIFICATION_COMMIT)
    sources = proptest_source_bindings(root, PROPTEST_QUALIFICATION_COMMIT)
    actual_sources = proptest_source_bindings(root, source_checkpoint)
    before, after = copy.deepcopy(previous), copy.deepcopy(expected)
    for profile in (before, after):
        del profile['source_sha256']['Cargo.lock']
    retained = {b['path']: b['sha256'] for b in actual_sources}
    changed = {'Cargo.lock', 'crates/careops-core/Cargo.toml'}
    if (not strict_equal(before, after) or not strict_equal(current, expected)
            or not strict_equal(actual_sources, sources)
            or any(retained[b['path']] != b['sha256']
                   for b in thiserror_source_bindings(root, THISERROR_QUALIFICATION_COMMIT)
                   if b['path'] not in changed)
            or retained['crates/careops-core/tests/r60_proptest_contract.rs']
               != qualification['build_identity']['implementation_source_sha256']):
        raise ValueError('data promotion scope or exact binding mismatch: proptest source/profile')
    validate_proptest_successor_profile(
        git_blob(root, THISERROR_QUALIFICATION_COMMIT, 'crates/careops-core/Cargo.toml'),
        read('crates/careops-core/Cargo.toml'), read('Cargo.lock'), qualification)
    if (not isinstance(receipt, dict) or type(receipt.get('schema_version')) is not int
            or receipt['schema_version'] != 1
            or receipt.get('scope') != 'proptest_core_dev_contract_checkpoint_only'
            or receipt.get('renewed_a7_acceptance') is not False
            or receipt.get('base_commit') != PROPTEST_BASE_COMMIT
            or not strict_equal(receipt.get('shared_bindings'), expected)
            or not strict_equal(receipt.get('source_bindings'), sources)
            or not strict_equal(receipt.get('exact_dependency'), qualification['exact_dependency'])
            or qualification.get('decision') != 'adopt_for_bounded_R60'
            or receipt.get('qualification') != {'commit': PROPTEST_BASE_COMMIT,
                'path': PROPTEST_QUALIFICATION, 'sha256': digest(qraw)}):
        raise ValueError('data promotion scope or exact binding mismatch: proptest receipt')


def verify_shared_promotion(root, join, bindings, reference):
    validate_shared_history(root, join, reference)
    _, receipt = _anchored_receipt(
        root, SHARED_RECEIPT, SHARED_QUALIFICATION_COMMIT,
        'shared trusted import promotion needs exact compatibility evidence',
        'immutable shared trusted import compatibility receipt changed')
    expected = shared_bindings(root, SHARED_QUALIFICATION_COMMIT)
    # Always validate the original immutable receipt against its original profile.
    validate_shared_receipt(receipt, expected, bindings, reference)
    current = shared_bindings(root)
    verify_proptest_successor(root, expected, current)


def _protected_paths(root, checkpoint, directories):
    tracked = subprocess.check_output(
        ['git', 'ls-tree', '-r', '--name-only', checkpoint, '--', *directories],
        cwd=root, text=True).splitlines()
    return set(tracked).union(CURRENT_EXTRA_SOURCES, SHARED_SOURCES, SHA2_SOURCES, PROPTEST_SOURCES,
                              DRIVERS, NATIVE_SOURCES, CLI_DRIVERS, (SOURCE, REFERENCE))


def _current_source_paths(root):
    """Require the complete qualified source tree and the saved, readable fixture."""
    root = Path(root)
    directories = (*CURRENT_SOURCE_DIRS, PRE_FIX_FIXTURE)
    try:
        tracked = _protected_paths(root, READABLE_SOURCE_COMMIT, directories)
        for directory in directories:
            live = set()
            source_dir = root / directory
            if source_dir.is_symlink() or not source_dir.is_dir():
                raise ValueError('data promotion scope or exact binding mismatch: source directory')
            for path in source_dir.rglob('*'):
                if path.is_symlink():
                    raise ValueError('data promotion scope or exact binding mismatch: symlinked source')
                if path.is_file():
                    live.add(path.relative_to(root).as_posix())
                elif not path.is_dir():
                    raise ValueError('data promotion scope or exact binding mismatch: nonregular source')
            if live != {p for p in tracked if p.startswith(directory + '/')}:
                raise ValueError('data promotion scope or exact binding mismatch: source tree')
    except (OSError, subprocess.CalledProcessError) as error:
        raise ValueError('required current source checkpoint unavailable') from error
    return sorted(tracked)


def _runtime_source_fingerprint(root):
    """Independently verify the runtime inputs labelled by the ED build."""
    kairos = Path(root) / 'libs/kairos'
    paths = [kairos / 'Cargo.toml']
    for name in ('types', 'rng', 'core', 'des', 'state', 'abm'):
        crate = kairos / 'crates' / f'kairo-ecs-{name}'
        paths.append(crate / 'Cargo.toml')
        source_dir = crate / 'src'
        if crate.is_symlink() or source_dir.is_symlink() or not source_dir.is_dir():
            raise ValueError('data promotion scope or exact binding mismatch: runtime directory')
        for path in source_dir.rglob('*'):
            if path.is_symlink():
                raise ValueError('data promotion scope or exact binding mismatch: runtime symlink')
            if path.is_file():
                if path.suffix == '.rs':
                    paths.append(path)
            elif not path.is_dir():
                raise ValueError('data promotion scope or exact binding mismatch: nonregular runtime source')
    paths.sort(key=lambda p: p.relative_to(kairos).as_posix())
    if len(paths) != 40:
        raise ValueError('data promotion scope or exact binding mismatch: runtime inputs')
    hasher = hashlib.sha256(b'careops.kairos.runtime-source.v1\0')
    for path in paths:
        if path.is_symlink() or not path.is_file():
            raise ValueError('data promotion scope or exact binding mismatch: runtime input')
        name = path.relative_to(kairos).as_posix().encode()
        content = path.read_bytes()
        for value in (name, content):
            hasher.update(len(value).to_bytes(8, 'little'))
            hasher.update(value)
    return hasher.hexdigest()


def _is_sha256(value):
    return (isinstance(value, str) and len(value) == 64
            and all(character in '0123456789abcdef' for character in value))


def validate_dependency_source_successor(root, previous, actual, cases):
    """Admit only the published dependency checkpoint and its actual Linux replay."""
    root = Path(root)
    try:
        raw = (root / DEPENDENCY_REPLAY).read_bytes()
    except OSError as error:
        raise ValueError('dependency successor needs immutable replay evidence') from error
    if digest(raw) != DEPENDENCY_REPLAY_SHA256:
        raise ValueError('immutable dependency successor replay changed')
    replay = json.loads(raw)
    verify_runtime_checkpoint(root, DEPENDENCY_SOURCE_COMMIT, GPU_RUNTIME, replay,
                              (DEPENDENCY_SOURCE_COMMIT, DEPENDENCY_SOURCE_TREE))
    source_tree = subprocess.check_output(
        ['git', 'rev-parse', DEPENDENCY_SOURCE_COMMIT + '^{tree}'], cwd=root, text=True).strip()
    checkpoint = {path: digest(git_blob(root, DEPENDENCY_SOURCE_COMMIT, path))
                  for path in previous}
    changed = {path: {'before_sha256': previous[path], 'after_sha256': checkpoint[path]}
               for path in previous if previous[path] != checkpoint[path]}
    try:
        run, build = replay['replay'], replay['native_build']
        checks = run['adversarial_checks']
        expected_rejections = [
            'batch-control-hash', 'invocation-model-binding', 'duplicate-control-key',
            'float-seed', 'float-horizon', 'float-seed-list', 'float-table-rows',
            'part-hash', 'row-offset', 'boolean-requiredness-alias',
            'float-provenance-self-declared', 'float-provenance-physical',
            'wrong-sequence-rehashed', 'wrong-patient-rehashed',
        ]
        if (source_tree != DEPENDENCY_SOURCE_TREE
                or set(changed) != {'Cargo.lock', 'fuzz/Cargo.lock', 'fuzz/Cargo.toml'}
                or not strict_equal(actual, checkpoint)
                or not strict_equal(replay['changed_protected_sources'], changed)
                or replay['prior_readable_replay_sha256'] != READABLE_REPLAY_SHA256
                or replay['scope'] != 'native_ed_dependency_source_successor_only'
                or type(replay['schema_version']) is not int or replay['schema_version'] != 1
                or replay['renewed_a7_acceptance'] is not False
                or replay['runtime_commit'] != GPU_RUNTIME
                or replay['runtime_source_revision'] != CURRENT_RUNTIME
                or replay['runtime_source_sha256'] != CURRENT_RUNTIME_SOURCE_SHA256
                or type(replay['protected_sources']) is not int
                or replay['protected_sources'] != len(checkpoint)
                or replay['protected_sources_sha256'] != digest(json.dumps(checkpoint, sort_keys=True).encode())
                or build['source_tree'] != source_tree
                or build['binary_sha256'] != 'e739850787b3b1fd145f887d043e1f6192bd68d575551490a0334d20302b3c46'
                or run['host'] != 'x86_64-unknown-linux-gnu'
                or run['python'] != '3.15.1' or run['pyarrow'] != '26.0.0' or run['polars'] != '2.1.0'
                or type(run['polars_threads']) is not int or run['polars_threads'] != 1
                or run['source_dirty'] is not False or type(run['exit_code']) is not int or run['exit_code'] != 0
                or type(run['cases']) is not int or run['cases'] != len(cases)
                or not strict_equal(run['input_summary_exit_rows'], cases)
                or run['input_summary_exit_sha256'] != digest(json.dumps(cases, separators=(',', ':')).encode())
                or run['reference_sha256'] != digest((root / REFERENCE).read_bytes())
                or run['driver_sha256'] != checkpoint['tools/ed_native_benchmarks.py']
                or not strict_equal(run['budgets'], {'max_wall_seconds': 10.0,
                    'max_rss_bytes': 256 * 1024 * 1024, 'max_output_bytes': 8 * 1024 * 1024})
                or not strict_equal(checks['rejected'], expected_rejections)
                or checks['original_bytes_restored'] is not True
                or any(checks[key] != 'pass' for key in ('zero_work', 'oversized_input_preflight', 'dev_full'))
                or any(checks[key]['status'] != 'pass'
                       for key in ('slow_stdout_consumer', 'blocked_child_termination'))):
            raise ValueError('data promotion scope or exact binding mismatch: dependency successor source/profile')
    except (KeyError, TypeError) as error:
        raise ValueError('dependency successor needs complete replay evidence') from error


@_with_blob_batch
def validate_current_sources(root, receipt):
    """Check both the original 110 inputs and the exact qualified successor."""
    root = Path(root)
    original = {path: digest(git_blob(root, CURRENT_SOURCE_COMMIT, path))
                for path in _protected_paths(root, CURRENT_SOURCE_COMMIT, CURRENT_SOURCE_DIRS)}
    # R132 reconstructs these three original files and checks every part against this manifest.
    manifest = json.loads(git_blob(root, CURRENT_SOURCE_COMMIT, f'{PRE_FIX_FIXTURE}/manifest.json'))
    original.update({f"{PRE_FIX_FIXTURE}/{part['file']}": part['sha256']
                     for table in manifest['tables'] for part in table['parts']})
    if not strict_equal(receipt.get('source_sha256'), original):
        raise ValueError('data promotion scope or exact binding mismatch: original runtime source/profile')

    raw_replay = (root / READABLE_REPLAY).read_bytes()
    if digest(raw_replay) != READABLE_REPLAY_SHA256:
        raise ValueError('immutable readable-source replay changed')
    replay = json.loads(raw_replay)
    if (replay.get('prior_readable_replay_sha256') != PRIOR_READABLE_REPLAY_SHA256
            or digest((root / PRIOR_READABLE_REPLAY).read_bytes()) != PRIOR_READABLE_REPLAY_SHA256):
        raise ValueError('immutable readable-source predecessor replay changed')
    source_tree = subprocess.check_output(['git', 'rev-parse', READABLE_SOURCE_COMMIT + '^{tree}'],
                                          cwd=root, text=True).strip()
    verify_runtime_checkpoint(root, READABLE_SOURCE_COMMIT, GPU_RUNTIME, replay,
                              (READABLE_SOURCE_COMMIT, source_tree))
    gpu_bytes = git_blob(root, GPU_SOURCE_COMMIT, GPU_RECEIPT)
    cases = [[row[key] for key in ('case', 'repeat', 'kind', 'input_sha256', 'current_summary_sha256', 'exit_code')]
             for row in json.loads(gpu_bytes)['cases']]
    if (replay['prior_gpu_receipt_sha256'] != digest(gpu_bytes) or digest(gpu_bytes) != GPU_RECEIPT_SHA256
            or replay['cases'] != len(cases) or replay['runtime_commit'] != GPU_RUNTIME
            or replay['runtime_source_revision'] != CURRENT_RUNTIME
            or replay['input_summary_exit_sha256'] != digest(json.dumps(cases, separators=(',', ':')).encode())):
        raise ValueError('readable-source replay differs from the qualified GPU cases')
    paths = _current_source_paths(root)
    checkpoint = {path: digest(git_blob(root, READABLE_SOURCE_COMMIT, path)) for path in paths}
    actual = {}
    for path in paths:
        source = root / path
        if source.is_symlink() or not source.is_file():
            raise ValueError('data promotion scope or exact binding mismatch: source file')
        actual[path] = digest(source.read_bytes())
    if (replay['protected_sources'] != len(checkpoint)
            or replay['protected_sources_sha256'] != digest(json.dumps(checkpoint, sort_keys=True).encode())):
        raise ValueError('data promotion scope or exact binding mismatch: readable runtime source/profile')
    validate_dependency_source_successor(root, checkpoint, actual, cases)


def validate_current_cases(receipt, prior, reference):
    """Compare all actual successor cases to the frozen, validated old cases."""
    try:
        prior_rows = {(r['case'], r['repeat'], r['kind']): r for r in prior['cases']}
        rows = []
        if not isinstance(receipt.get('cases'), list):
            raise ValueError('invalid current runtime compatibility cases')
        for row in receipt['cases']:
            if not isinstance(row, dict) or set(row) != {
                    'case', 'repeat', 'kind', 'input_sha256', 'baseline_summary_sha256',
                    'current_summary_sha256', 'exit_code', 'manifest_sha256'} or not _is_sha256(row['manifest_sha256']):
                raise ValueError('invalid current runtime compatibility case')
            old = prior_rows[(row['case'], row['repeat'], row['kind'])]
            rows.append({**{k: row[k] for k in ('case', 'repeat', 'kind', 'input_sha256',
                                                'baseline_summary_sha256', 'current_summary_sha256')},
                         'baseline_exit': old['baseline_exit'], 'current_exit': row['exit_code']})
        validate_receipt({'schema_version': 1, 'scope': 'observer_capture_summary_parity_only',
                          'renewed_a7_acceptance': False, 'seed': 7, 'bindings': {}, 'cases': rows},
                         {}, reference)
    except (KeyError, TypeError) as error:
        raise ValueError('invalid current runtime compatibility cases') from error


def verify_runtime_checkpoint(root, checkpoint, runtime, receipt, recorded_source):
    """Bind a frozen run to its recorded source and the pin in a verified public ancestor."""
    if not isinstance(receipt, dict) or (receipt.get('source_commit'), receipt.get('source_tree')) != recorded_source:
        raise ValueError('recorded runtime source commitment changed')
    ancestry = subprocess.run(['git', 'merge-base', '--is-ancestor', checkpoint, 'HEAD'], cwd=root,
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False)
    if ancestry.returncode:
        raise ValueError('public runtime checkpoint unavailable or outside this history')
    entry = subprocess.check_output(['git', 'ls-tree', checkpoint, '--', 'libs/kairos'], cwd=root)
    if entry != f'160000 commit {runtime}\tlibs/kairos\n'.encode():
        raise ValueError('runtime checkpoint gitlink mismatch')


def verify_current_runtime_successor(root, join, bindings, reference):
    """Verify the 442 summary baseline and the exact GPU successor receipt."""
    root = Path(root)
    if bindings['data_commit'] != SHARED_DATA_PROMOTION:
        raise ValueError('unqualified data source revision')
    if bindings['polars_commit'] != SHARED_POLARS:
        raise ValueError('unqualified Polars source revision')

    validate_shared_history(root, join, reference)
    _, shared = _anchored_receipt(
        root, SHARED_RECEIPT, SHARED_QUALIFICATION_COMMIT,
        'shared trusted import promotion needs exact compatibility evidence',
        'immutable shared trusted import compatibility receipt changed')
    original = shared_bindings(root, SHARED_QUALIFICATION_COMMIT)
    historical = _historical_summary_bindings(root, SHARED_QUALIFICATION_COMMIT,
                                               SHARED_DATA_PROMOTION, join, reference)
    validate_shared_receipt(shared, original, historical, reference)
    verify_proptest_successor(root, original, shared_bindings(root, PROPTEST_QUALIFICATION_COMMIT),
                              source_checkpoint=PROPTEST_QUALIFICATION_COMMIT)

    receipt_bytes, receipt = _anchored_receipt(
        root, CURRENT_RECEIPT, CURRENT_RECEIPT_COMMIT,
        'current runtime needs exact compatibility evidence',
        'immutable current runtime compatibility receipt changed')
    try:
        if digest(receipt_bytes) != CURRENT_RECEIPT_SHA256:
            raise ValueError('immutable current runtime compatibility receipt changed')
        verify_runtime_checkpoint(root, CURRENT_SOURCE_COMMIT, CURRENT_RUNTIME, receipt, CURRENT_RECORDED_SOURCE)
        gpu_successor = bindings['runtime_commit'] == GPU_RUNTIME
        owner_bytes = (git_blob(root, CURRENT_SOURCE_COMMIT, OWNER_CONTRACT) if gpu_successor
                       else (root / OWNER_CONTRACT).read_bytes())
        owner = json.loads(owner_bytes)
        if (not isinstance(receipt, dict) or type(receipt.get('schema_version')) is not int
                or receipt['schema_version'] != 1
                or receipt.get('scope') != 'kairos_44261eb_ed_native_summary_parity_only'
                or receipt.get('renewed_a7_acceptance') is not False
                or receipt.get('runtime_commit') != CURRENT_RUNTIME
                or receipt.get('data_commit') != SHARED_DATA_PROMOTION
                or receipt.get('polars_commit') != SHARED_POLARS
                or receipt.get('runtime_source_sha256') != CURRENT_RUNTIME_SOURCE_SHA256
                or type(receipt.get('runtime_input_count')) is not int or receipt['runtime_input_count'] != 40
                or receipt.get('reference_sha256') != digest((root / REFERENCE).read_bytes())
                or owner['kairos_commit'] != CURRENT_RUNTIME
                or owner['owner_ci']['head_sha'] != CURRENT_RUNTIME
                or owner['owner_ci']['conclusion'] != 'success'
                or set(owner['owner_ci']['passed_hosts']) != {'x86_64-unknown-linux-gnu', 'aarch64-apple-darwin'}
                or receipt.get('owner_run') != owner['owner_ci']['run_url']
                or _runtime_source_fingerprint(root) != CURRENT_RUNTIME_SOURCE_SHA256):
            raise ValueError('data promotion scope or exact binding mismatch: current runtime receipt')
        validate_current_sources(root, receipt)
        for key in ('benchmark_report_sha256', 'binary_sha256', 'model_contract_sha256'):
            if not _is_sha256(receipt.get(key)):
                raise ValueError('current runtime needs exact compatibility evidence')
        toolchain = receipt['toolchain']
        if (not isinstance(toolchain, dict) or not isinstance(toolchain.get('rustc'), list)
                or not toolchain['rustc'] or not toolchain['rustc'][0].startswith('rustc 1.99.1 ')
                or not toolchain.get('cargo', '').startswith('cargo 1.100.0 ')
                or toolchain.get('python') != '3.15.1' or toolchain.get('pyarrow') != '26.0.0'
                or toolchain.get('polars_python') != '2.1.0'):
            raise ValueError('current runtime needs exact compatibility toolchain evidence')

        validate_current_cases(receipt, shared['summary_compatibility'], reference)
        checks = receipt['checks']
        expected_rejections = [
            'batch-control-hash', 'invocation-model-binding', 'duplicate-control-key',
            'float-seed', 'float-horizon', 'float-seed-list', 'float-table-rows',
            'part-hash', 'row-offset', 'boolean-requiredness-alias',
            'float-provenance-self-declared', 'float-provenance-physical',
            'wrong-sequence-rehashed', 'wrong-patient-rehashed',
        ]
        if (not strict_equal(checks['rejected'], expected_rejections)
                or checks['original_bytes_restored'] is not True
                or any(checks[k] != 'pass' for k in ('zero_work', 'oversized_input_preflight',
                    'slow_stdout_consumer', 'blocked_child_termination'))
                or checks['dev_full'] != 'unverified'
                or any(type(checks[k]) is not int or checks[k] != value for k, value in (
                    ('core_allocation_tests', 1), ('ed_native_tests', 13),
                    ('ed_cli_consumer_tests', 4), ('independent_python_reader_tests', 5),
                    ('hhs_contract_tests', 11)))):
            raise ValueError('current runtime needs exact negative-control evidence')
        expected_logs = {'build-integrated.log', 'core-allocation-test.log', 'ed-native-tests.log',
                         'ed-cli-consumer-tests.log', 'r131-fixture.log', 'r131-python-reader.log',
                         'r132-fixture.log', 'r132-python-reader.log', 'hhs-check.log', 'hhs-test.log'}
        if not isinstance(receipt['log_sha256'], dict) or set(receipt['log_sha256']) != expected_logs or not all(
                _is_sha256(value) for value in receipt['log_sha256'].values()):
            raise ValueError('current runtime needs exact check log evidence')
        if gpu_successor:
            verify_gpu_successor(root, receipt_bytes, shared['summary_compatibility'], reference)
    except (OSError, KeyError, TypeError, subprocess.CalledProcessError) as error:
        raise ValueError('current runtime needs exact compatibility evidence') from error


def verify_gpu_successor(root, previous_receipt, prior_cases, reference):
    raw = (root / GPU_RECEIPT).read_bytes()
    if digest(raw) != GPU_RECEIPT_SHA256:
        raise ValueError('immutable GPU successor compatibility receipt changed')
    receipt = json.loads(raw)
    verify_runtime_checkpoint(root, GPU_SOURCE_COMMIT, GPU_RUNTIME, receipt, GPU_RECORDED_SOURCE)
    subprocess.run(['git', 'diff', '--quiet', CURRENT_SOURCE_COMMIT, GPU_SOURCE_COMMIT, '--',
                    *_current_source_paths(root)], cwd=root, check=True)
    owner_bytes = (root / OWNER_CONTRACT).read_bytes()
    owner = json.loads(owner_bytes)
    if (receipt['runtime_commit'] != GPU_RUNTIME
            or receipt['runtime_source_revision'] != CURRENT_RUNTIME
            or receipt['runtime_source_sha256'] != CURRENT_RUNTIME_SOURCE_SHA256
            or receipt['prior_parity_sha256'] != digest(previous_receipt)
            or owner_bytes != git_blob(root, GPU_SOURCE_COMMIT, OWNER_CONTRACT)
            or receipt['owner_receipt_sha256'] != digest(owner_bytes)
            or owner['owner_ci']['head_sha'] != GPU_RUNTIME
            or owner['owner_ci']['conclusion'] != 'success'
            or receipt['owner_run'] != owner['owner_ci']['run_url']):
        raise ValueError('GPU successor source or exact owner evidence mismatch')
    validate_current_cases(receipt, prior_cases, reference)
