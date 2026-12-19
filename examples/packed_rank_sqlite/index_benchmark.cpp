// Native SQLite comparison for a query on the rounded mean of three bytes.
// Build with c++ -O3 -DNDEBUG -std=c++17 examples/packed_rank_sqlite/index_benchmark.cpp -lsqlite3 -o /tmp/morph-index
// With no arguments, prints one JSON report. --smoke runs a small setup/verification.
// --changed keeps the original sparse keys and changes the first mix only.
// --probe prices longer scans from two pairs of reads on that same query.
// --reuse asks distinct targets on one snapshot, keeping or discarding the misses.
// --ordered asks for duplicate-preserving raw ranges before and after replacements.
#include "changed_query.hpp"
#include <sqlite3.h>
#include <unistd.h>
#include <algorithm>
#include <array>
#include <chrono>
#include <cstdint>
#include <cstdlib>
#include <filesystem>
#include <iomanip>
#include <iostream>
#include <memory>
#include <numeric>
#include <optional>
#include <random>
#include <stdexcept>
#include <string>
#include <tuple>
#include <vector>

using morph_bench::Codec;
using morph_bench::Weights;
using morph_bench::Plan;
using morph_bench::Scan;
using morph_bench::join_gaps;
using Clock = std::chrono::steady_clock;
using Raw = uint32_t;
constexpr Raw universe = 1u << 24;
constexpr std::array<unsigned, 4> targets = {0, 32, 128, 180};
constexpr int measured_passes = 13;
constexpr unsigned shuffle_seed = 73151;
constexpr unsigned sparse_stride = 16;

void require(bool ok, const std::string &reason) {
    if (!ok)
        throw std::runtime_error(reason);
}
double elapsed(Clock::time_point start) {
    return std::chrono::duration<double>(Clock::now() - start).count();
}
std::string json(const std::string &s) {
    std::string out = "\"";
    for (char c : s) {
        if (c == '"' || c == '\\')
            out += '\\';
        out += c;
    }
    return out + '"';
}

struct Scratch {
    std::filesystem::path path;
    Scratch() {
        auto pattern = (std::filesystem::temp_directory_path() / "morph-index-XXXXXX").string();
        require(mkdtemp(pattern.data()) != nullptr, "cannot create temporary directory");
        path = pattern;
    }
    ~Scratch() {
        std::error_code ignored;
        std::filesystem::remove_all(path, ignored);
    }
};

struct Database {
    sqlite3 *db = nullptr;
    explicit Database(const std::filesystem::path &path) {
        require(sqlite3_open(path.c_str(), &db) == SQLITE_OK, "cannot open database");
    }
    Database(const Database &) = delete;
    ~Database() { sqlite3_close(db); }
    void exec(const char *sql) {
        char *message = nullptr;
        if (sqlite3_exec(db, sql, nullptr, nullptr, &message) != SQLITE_OK) {
            std::string error = message ? message : sqlite3_errmsg(db);
            sqlite3_free(message);
            throw std::runtime_error(error);
        }
    }
};

struct Statement {
    sqlite3_stmt *s = nullptr;
    Statement(Database &db, const std::string &sql) {
        require(sqlite3_prepare_v2(db.db, sql.c_str(), -1, &s, nullptr) == SQLITE_OK,
                "prepare failed: " + sql);
    }
    Statement(const Statement &) = delete;
    ~Statement() { sqlite3_finalize(s); }
    void bind(int slot, int64_t value) {
        require(sqlite3_bind_int64(s, slot, value) == SQLITE_OK, "bind failed");
    }
    void done() {
        int rc = sqlite3_step(s);
        if (rc != SQLITE_DONE)
            throw std::runtime_error(sqlite3_errmsg(sqlite3_db_handle(s)));
        sqlite3_reset(s);
    }
};

enum class Layout { Packed, Clustered, Cover, Fetch };
constexpr std::array<Layout, 4> layouts = {Layout::Packed, Layout::Clustered, Layout::Cover,
                                           Layout::Fetch};
const char *name(Layout l) {
    return std::array{"packed", "ordinary_clustered", "ordinary_covering",
                      "ordinary_fetch"}[int(l)];
}
bool key_table(Layout l) { return l == Layout::Packed || l == Layout::Clustered; }

void insert_keys(Database &db, const char *sql, std::vector<Raw> &keys) {
    std::sort(keys.begin(), keys.end());
    Statement insert(db, sql);
    for (auto key : keys) {
        insert.bind(1, key);
        insert.done();
    }
}

struct Store {
    Layout layout;
    std::filesystem::path path;
    Database db;
    double build = 0;
    uintmax_t bytes = 0;
    std::vector<std::unique_ptr<Statement>> reads;
    std::string plan;

    Store(Layout kind, const Scratch &dir, const Codec &codec, const std::vector<Raw> &rows,
          bool memory = false)
        : layout(kind), path(memory ? std::filesystem::path(":memory:")
                                   : dir.path / (std::string(name(kind)) + ".db")), db(path) {
        db.exec("PRAGMA page_size=4096; PRAGMA cache_size=-32768; PRAGMA mmap_size=0;"
                "PRAGMA journal_mode=DELETE; PRAGMA synchronous=FULL; PRAGMA temp_store=FILE;");
        auto start = Clock::now();
        db.exec("BEGIN");
        if (key_table(layout)) {
            db.exec("CREATE TABLE records (k INTEGER PRIMARY KEY)");
            std::vector<Raw> keys;
            keys.reserve(rows.size());
            for (auto raw : rows) {
                keys.push_back(layout == Layout::Packed ? codec.pack(raw)
                                                        : (Raw(codec.summary(raw)) << 24) | raw);
            }
            insert_keys(db, "INSERT INTO records VALUES (?)", keys);
        } else {
            db.exec(layout == Layout::Cover
                        ? "CREATE TABLE records (raw INTEGER PRIMARY KEY, t INTEGER NOT NULL)"
                        : "CREATE TABLE records (raw INTEGER NOT NULL, t INTEGER NOT NULL)");
            Statement insert(db, "INSERT INTO records(raw,t) VALUES (?,?)");
            for (auto raw : rows) {
                insert.bind(1, raw);
                insert.bind(2, codec.summary(raw));
                insert.done();
            }
            db.exec("CREATE INDEX by_mean ON records(t)");
        }
        db.exec("COMMIT");
        build = elapsed(start);
        if (!memory) bytes = std::filesystem::file_size(path);
        const std::string filter =
            key_table(layout) ? " FROM records WHERE k>=? AND k<?" : " FROM records WHERE t=?";
        const std::string read =
            std::string("SELECT ") + (key_table(layout) ? "k" : "raw") + filter;
        for (const auto &sql : {"SELECT 1" + filter + " LIMIT 1", "SELECT count(*)" + filter, read})
            reads.push_back(std::make_unique<Statement>(db, sql));
        Statement explain(db, "EXPLAIN QUERY PLAN " + read);
        require(sqlite3_step(explain.s) == SQLITE_ROW, "missing query plan");
        plan = reinterpret_cast<const char *>(sqlite3_column_text(explain.s, 3));
        if (layout == Layout::Cover)
            require(plan.find("COVERING") != std::string::npos, plan);
        if (layout == Layout::Fetch)
            require(plan.find("USING INDEX") != std::string::npos, plan);
        if (key_table(layout))
            require(plan.find("PRIMARY KEY") != std::string::npos, plan);
        std::cerr << name(layout) << " built ";
        if (memory) std::cerr << "in memory";
        else std::cerr << bytes << " bytes";
        std::cerr << " in " << build << " s\n";
    }
};

struct Result {
    uint64_t count = 0, sum = 0, squares = 0;
    void add(Raw raw) {
        ++count;
        sum += raw;
        squares += uint64_t(raw) * raw;
    }
    bool operator==(const Result &b) const {
        return std::tie(count, sum, squares) == std::tie(b.count, b.sum, b.squares);
    }
};

enum Method { Seek, Count, Recover };
const char *method_name(int m) { return std::array{"first", "count", "recover"}[m]; }

Result query(Store &store, const Codec &codec, unsigned t, int method,
             std::vector<Raw> *collected = nullptr) {
    auto &stmt = *store.reads[method];
    if (store.layout == Layout::Packed) {
        stmt.bind(1, codec.begin(t));
        stmt.bind(2, codec.begin(t + 1));
    } else if (store.layout == Layout::Clustered) {
        stmt.bind(1, int64_t(t) << 24);
        stmt.bind(2, int64_t(t + 1) << 24);
    } else
        stmt.bind(1, t);
    Result result;
    auto cursor = codec.cursor();
    int rc;
    while ((rc = sqlite3_step(stmt.s)) == SQLITE_ROW) {
        auto key = sqlite3_column_int64(stmt.s, 0);
        if (method == Recover) {
            Raw raw = store.layout == Layout::Packed ? cursor.unpack(Raw(key))
                                                     : Raw(key) & (universe - 1);
            result.add(raw);
            if (collected)
                collected->push_back(raw);
        } else
            result.count = uint64_t(key);
    }
    require(rc == SQLITE_DONE, "query failed");
    sqlite3_reset(stmt.s);
    return result;
}

std::vector<Raw> population(unsigned stride) {
    std::vector<Raw> rows;
    rows.reserve(universe / stride);
    // A fixed bijection of the low 24 bits gives exactly 1/stride of the complete domain.
    for (Raw raw = 0; raw < universe; ++raw)
        if (((raw * 2654435761u) & (universe - 1)) < universe / stride)
            rows.push_back(raw);
    return rows;
}

struct Sample {
    unsigned starts = 0, keys = 0;
    double seconds = 0;
};

// Solve time = starts * s + keys * b. Only the ratio s/b matters.
unsigned fitted_gap(Sample narrow, Sample wide) {
    const double det = double(narrow.starts) * wide.keys - double(wide.starts) * narrow.keys;
    const double s = narrow.seconds * wide.keys - wide.seconds * narrow.keys;
    const double b = wide.seconds * narrow.starts - narrow.seconds * wide.starts;
    if (det <= 0 || s <= 0) return 1;
    if (b <= 0) return universe;
    return unsigned(std::clamp(s / b, 1.0, double(universe)));
}

constexpr std::size_t probe_group = 16;

template<class Read>
unsigned probe_scan(const Plan &plan, Read read) {
    const auto n = plan.size();
    if (n <= 4 * probe_group) {
        for (auto [lo, hi] : plan) read(lo, hi);
        return 1;
    }
    // Alternate which side of each cut pays for the extra keys. All four
    // groups contribute to the result; only three untouched stretches remain.
    const auto first = plan.begin() + (n / 4 - probe_group);
    const auto second = plan.begin() + (3 * n / 4 - probe_group);
    Sample narrow, wide;
    auto pair = [&](auto start, bool wide_first) {
        for (bool bridge : {wide_first, !wide_first}) {
            auto &sample = bridge ? wide : narrow;
            const auto before = Clock::now();
            join_gaps(start, start + probe_group, bridge ? universe : 1, [&](Raw lo, Raw hi) {
                ++sample.starts;
                sample.keys += hi - lo;
                read(lo, hi);
            });
            sample.seconds += elapsed(before);
            start += probe_group;
        }
    };
    pair(first, false);
    pair(second, true);
    const auto gap = fitted_gap(narrow, wide);
    join_gaps(plan.begin(), first, gap, read);
    join_gaps(first + 2 * probe_group, second, gap, read);
    join_gaps(second + 2 * probe_group, plan.end(), gap, read);
    return gap;
}

struct Trial {
    enum Kind { Exact, Fixed, Envelope, Second, Probe };
    const char *name;
    Kind kind;
    unsigned gap = 1;
};
constexpr Trial one{"one-gap", Trial::Fixed}, gap128{"128", Trial::Fixed, 128},
                gap512{"512", Trial::Fixed, 512}, envelope{"envelope", Trial::Envelope},
                probe{"two-pair", Trial::Probe};

using Nanos = std::chrono::nanoseconds;
Nanos elapsed_ns(Clock::time_point start) {
    return std::chrono::duration_cast<Nanos>(Clock::now() - start);
}

struct Recovery {
    const char *fixed_name = nullptr;
    Nanos fixed = Nanos::max(), sampled{}, lookup{};
};

unsigned reference_parent(Raw raw) {
    const int h = ((raw >> 16) + ((raw >> 8) & 255) + 1) / 2;
    // Certified independently in index_codec_check.cpp.
    return unsigned(430159 * h + 569841 * int(raw & 255) + 500000) / 1000000;
}

template<class Accept>
void scan_keys(Statement &stmt, Raw lo, Raw hi, Accept accept) {
    stmt.bind(1, lo);
    stmt.bind(2, hi);
    int rc;
    while ((rc = sqlite3_step(stmt.s)) == SQLITE_ROW)
        accept(Raw(sqlite3_column_int64(stmt.s, 0)));
    require(rc == SQLITE_DONE, "changed read failed");
    sqlite3_reset(stmt.s);
}

template<std::size_t N>
Recovery compare_scans(Store &store, const Codec &old, const std::vector<Raw> &rows,
                       unsigned target, const std::array<Trial, N> &trials, Statement *second = nullptr) {
    std::vector<Raw> truth, got;
    for (auto raw : rows)
        if (reference_parent(raw) == target) truth.push_back(raw);
    got.reserve(truth.size());
    store.db.exec("BEGIN");
    std::array<unsigned, N> order;
    std::iota(order.begin(), order.end(), 0);
    struct Run {
        Nanos time{};
        unsigned starts = 0, keys = 0, rows = 0, gap = 0;
    };
    std::array<std::array<Run, measured_passes>, N> timings{};
    std::mt19937 random(shuffle_seed);
    std::cout << "plan starts keys rows matches plan+read_us(median)"
              << (second ? "\n" : " gap\n");
    for (int pass = -1; pass < measured_passes; ++pass) {
        std::shuffle(order.begin(), order.end(), random);
        for (auto i : order) {
            const auto &trial = trials[i];
            const bool indexed = trial.kind == Trial::Second;
            auto &stmt = indexed ? *second : *store.reads[Recover];
            got.clear();
            auto cursor = old.cursor();
            Run run;
            const auto before = Clock::now();
            const auto mode = trial.kind == Trial::Exact ? Scan::exact :
                              trial.kind == Trial::Envelope ? Scan::envelope : Scan::bridge_one;
            const auto plan = indexed ? Plan{} : changed_plan(old, target, mode);
            auto read = [&](Raw lo, Raw hi) {
                ++run.starts;
                run.keys += hi - lo;
                scan_keys(stmt, lo, hi, [&](Raw k) {
                    const auto raw = indexed ? k & (universe - 1) : cursor.unpack(k);
                    ++run.rows;
                    if (indexed || mode == Scan::exact || changed_parent(old, raw) == target)
                        got.push_back(raw);
                });
            };
            if (indexed) {
                read(target << 24, (target + 1) << 24);
            } else if (trial.kind == Trial::Probe) {
                run.gap = probe_scan(plan, read);
            } else if (trial.kind == Trial::Fixed) {
                run.gap = trial.gap;
                join_gaps(plan.begin(), plan.end(), trial.gap, read);
            } else {
                for (auto [lo, hi] : plan) read(lo, hi);
            }
            run.time = elapsed_ns(before);
            std::sort(got.begin(), got.end());
            require(got == truth, "changed result differs from direct filter");
            if (pass >= 0) timings[i][pass] = run;
        }
    }
    store.db.exec("COMMIT");
    Recovery prices;
    for (unsigned i = 0; i < N; ++i) {
        auto &times = timings[i];
        std::sort(times.begin(), times.end(),
                  [](const Run &a, const Run &b) { return a.time < b.time; });
        const auto &t = times[6]; // work and cutoff of the same median-time call
        std::cout << trials[i].name << ' ' << t.starts << ' ' << t.keys << ' ' << t.rows
                  << ' ' << truth.size() << ' ' << t.time.count() / 1000.0;
        if (!second) std::cout << ' ' << (t.gap ? std::to_string(t.gap) : "all");
        std::cout << '\n';
        if (trials[i].kind == Trial::Second) prices.lookup = t.time;
        else if (trials[i].kind == Trial::Probe) prices.sampled = t.time;
        else if (t.time < prices.fixed) {
            prices.fixed = t.time;
            prices.fixed_name = trials[i].name;
        }
    }
    return prices;
}

void probe_study() {
    require(fitted_gap({2, 10, 11}, {1, 5, 5}) == 1, "indistinguishable prices");
    require(fitted_gap({2, 10, 266}, {1, 200, 328}) == gap128.gap, "wrong gap price");
    require(fitted_gap({2, 10, 1}, {1, 200, 21}) == 1 &&
            fitted_gap({2, 10, 3}, {1, 200, 1}) == universe, "nonpositive price");
    const Plan edges{{0, 1}, {129, 130}, {259, 260}};
    Plan joined;
    join_gaps(edges.begin(), edges.end(), gap128.gap,
              [&](Raw lo, Raw hi) { joined.emplace_back(lo, hi); });
    require(joined == Plan{{0, 130}, {259, 260}}, "half-open gap boundary");
    // The first plan with room to sample leaves just the final span.
    Plan tiny;
    std::array<unsigned, 4 * probe_group + 1> visits{};
    for (unsigned i = 0; i < visits.size(); ++i) tiny.emplace_back(3 * i, 3 * i + 1);
    probe_scan(tiny, [&](Raw lo, Raw hi) {
        for (auto k = lo; k < hi; ++k)
            if (k % 3 == 0) ++visits[k / 3];
    });
    for (auto count : visits) require(count == 1, "skipped or repeated probe result");

    Scratch tmp;
    const Codec old(Weights::morphic);
    const auto rows = population(sparse_stride);
    constexpr std::array trials{one, gap128, gap512, envelope, probe};
    for (bool memory : {true, false}) {
        Store store(Layout::Packed, tmp, old, rows, memory);
        for (unsigned target : {0, 16, 180}) {
            std::cout << (memory ? "memory" : "file") << " target " << target << '\n';
            compare_scans(store, old, rows, target, trials);
        }
    }
}

// One read transaction. No reader is told the next target or when to stop.
void reuse_study() {
    Scratch tmp;
    const Codec old(Weights::morphic);
    const auto rows = population(sparse_stride);
    Store store(Layout::Packed, tmp, old, rows);
    using Buckets = std::array<std::vector<Raw>, morph_bench::byte_values>;
    Buckets truth;
    for (auto raw : rows) truth[reference_parent(raw)].push_back(raw);
    auto &stmt = *store.reads[Recover];
    enum Route { Probe, Discard, Keep, Eager };
    using morph_bench::unread;
    std::cout << "order route requests starts rows peak_pending plan+read_us\n";
    store.db.exec("BEGIN");
    auto run = [&](const char *name, const std::vector<unsigned> &order, Route route) {
        auto start = Clock::now();
        morph_bench::Envelopes ranges;
        if (route == Keep || route == Discard) ranges = morph_bench::changed_envelopes(old);
        std::array<bool, morph_bench::byte_values> answered{};
        Buckets pending;
        unsigned requests = 0, starts = 0, read = 0, delivered = 0, peak = 0;
        Nanos time = elapsed_ns(start);
        for (auto t : order) {
            start = Clock::now();
            auto cursor = old.cursor();
            auto fetch = [&](Raw lo, Raw hi) {
                ++starts;
                scan_keys(stmt, lo, hi, [&](Raw k) {
                    ++read;
                    const auto raw = cursor.unpack(k);
                    const auto u = changed_parent(old, raw);
                    if (route == Keep || route == Eager || u == t) pending[u].push_back(raw);
                });
            };
            const auto prior = read;
            const auto saved = pending[t].size();
            if (route == Probe) {
                probe_scan(changed_plan(old, t, Scan::bridge_one), fetch);
            } else if (route == Eager) {
                if (!requests) fetch(0, universe);
            } else {
                auto [lo, hi] = route == Keep ? unread(ranges, answered, t) : ranges[t];
                if (lo < hi) fetch(lo, hi);
                answered[t] = true;
            }
            std::vector<Raw> answer;
            answer.swap(pending[t]);
            delivered += answer.size();
            if (route == Keep || route == Eager) peak = std::max(peak, read - delivered);
            time += elapsed_ns(start);
            std::sort(answer.begin(), answer.end());
            require(answer == truth[t], "snapshot answer differs from direct filter");
            ++requests;
            if (requests <= 2 || requests == order.size()) {
                std::cout << name << ' ' << std::array{"probe", "discard", "keep", "eager"}[route]
                          << ' ' << requests << ' ' << starts << ' ' << read << ' ' << peak
                          << ' ' << time.count() / 1000.0 << '\n';
            }
            if (route == Keep && order.size() <= 8)
                std::cout << "  target " << t << ": saved " << saved << " of " << answer.size()
                          << ", read " << read - prior << " more rows\n";
        }
        if (route == Keep && order.size() == truth.size())
            require(read == rows.size() && read == delivered, "incomplete or repeated scan");
        return std::pair{starts, peak};
    };
    std::vector<unsigned> all(truth.size());
    std::iota(all.begin(), all.end(), 0);
    for (auto route : {Probe, Discard, Keep, Eager}) {
        run("adjacent", {180, 181, 182, 183, 184, 185, 186, 187}, route);
        run("spread", {180, 52, 116, 244, 20, 84, 148, 212}, route);
        auto [starts, peak] = run("ascending", all, route);
        constexpr unsigned ascending_peak = 92399;
        if (route == Keep) require(starts == all.size() && peak == ascending_peak, "wrong ascending scan");
    }
    require(run("covered", {179, 181, 180}, Keep).first == 2, "redundant covered read");
    const auto high = run("high", {2, 5, 9, 17, 28, 47, 73, 99, 126, 153, 179, 205, 225,
                                   237, 245, 250, 253, 255}, Keep);
    constexpr unsigned worst_peak = 1006836;
    require(high.second == worst_peak, "wrong high-water mark");
    // Same requests on an empty snapshot: the two completed scans still
    // certify the third answer. Discard all evidence from the prior snapshot.
    store.db.exec("COMMIT; BEGIN; DELETE FROM records");
    for (auto &v : truth) v.clear();
    require(run("empty", {179, 181, 180}, Keep).first == 2, "lost empty coverage");
    store.db.exec("ROLLBACK");
}

// First count where the second order strictly wins. Charge the extra
// space once for the whole retention period, not once per query.
constexpr std::optional<int64_t> payback(Nanos scan, Nanos lookup, Nanos build, Nanos space) {
    if (scan <= lookup) return std::nullopt;
    return (build + space) / (scan - lookup) + 1;
}

using namespace std::chrono_literals;
static_assert(payback(11ns, 1ns, 19ns, 0ns) == 2);  // a single scan wins
static_assert(payback(11ns, 1ns, 19ns, 11ns) == 4); // three reads only tie
static_assert(!payback(1ns, 1ns, 19ns, 0ns) && !payback(1ns, 2ns, 19ns, 0ns));

// Keep the old tree available. Charge the additional ordering for reading
// and decoding its input, not just for loading precomputed keys.
void changed_study() {
    Scratch tmp;
    const Codec old(Weights::morphic);
    const auto rows = population(sparse_stride);
    Store store(Layout::Packed, tmp, old, rows);
    constexpr unsigned target = 180;
    auto &db = store.db;
    const auto start = Clock::now();
    db.exec("BEGIN; CREATE TABLE changed (k INTEGER PRIMARY KEY)");
    {
        Statement read(db, "SELECT k FROM records ORDER BY k");
        auto cursor = old.cursor();
        std::vector<Raw> keys;
        keys.reserve(rows.size());
        int rc;
        while ((rc = sqlite3_step(read.s)) == SQLITE_ROW) {
            const Raw raw = cursor.unpack(sqlite3_column_int(read.s, 0));
            keys.push_back((changed_parent(old, raw) << 24) | raw);
        }
        require(rc == SQLITE_DONE, "reading original keys failed");
        insert_keys(db, "INSERT INTO changed VALUES (?)", keys);
    }
    db.exec("COMMIT");
    const auto build = elapsed_ns(start);
    const auto bytes = std::filesystem::file_size(store.path) - store.bytes;
    std::cout << "second ordering: " << bytes << " extra bytes, " << build.count()
              << " ns to build\n";
    Statement second(db, "SELECT k FROM changed WHERE k>=? AND k<?");
    constexpr std::array trials{Trial{"exact", Trial::Exact}, one, gap128, gap512, envelope,
                                probe, Trial{"second", Trial::Second}};
    const auto prices = compare_scans(store, old, rows, target, trials, &second);
    std::cout << "best fixed in hindsight: " << prices.fixed_name << '\n';
    for (auto rate : {0ns, 1ns}) {
        const auto space = rate * int64_t(bytes);
        auto report = [&](Nanos scan) {
            const auto n = payback(scan, prices.lookup, build, space);
            if (n) std::cout << *n;
            else std::cout << "never";
        };
        std::cout << "space " << rate.count() << " ns/byte: first cheaper read count vs fixed ";
        report(prices.fixed);
        std::cout << ", vs two-pair ";
        report(prices.sampled);
        std::cout << '\n';
    }
}

using Record = std::pair<Raw, unsigned>;

template<class Emit>
void fetch_rows(Statement &query, Emit emit) {
    int rc;
    while ((rc = sqlite3_step(query.s)) == SQLITE_ROW) emit(query.s);
    require(rc == SQLITE_DONE, "range failed");
    sqlite3_reset(query.s);
}

template<class Read>
void ordered_read(const std::vector<Record> &truth, bool timed, Read read) {
    std::array<double, measured_passes> times{};
    for (int pass = -1; pass < (timed ? measured_passes : 0); ++pass) {
        const auto before = Clock::now();
        std::vector<Record> result;
        read(result);
        if (pass >= 0) times[pass] = elapsed(before) * 1e6;
        require(result == truth, "wrong raw range or duplicate order");
    }
    if (timed) {
        std::sort(times.begin(), times.end());
        std::cout << ' ' << times[6];
    }
}

// Match the two fixtures in examples/packed_rank_sqlite.rs. The reader
// knows the rounding rule and range but not which raw values occur.
void ordered_study(bool skewed) {
    Scratch tmp;
    std::vector<Raw> rows;
    constexpr Raw fixture_rows = 8192, duplicates = 16, duplicate_stride = 73, replacements = 64;
    for (Raw i = 0; i < fixture_rows; ++i) {
        Raw word = (i * 529229 + 17) % universe;
        rows.push_back(skewed ? 0xb4b400 | (word >> 16) : word);
    }
    for (unsigned i = 0; i < duplicates; ++i) rows.push_back(rows[duplicate_stride * i]);
    rows.insert(rows.end(), {0, universe - 1, 0x7f81dc, 0xb4b4b4});
    auto start = Clock::now();
    Codec codec(Weights::morphic);
    std::cout << (skewed ? "skewed" : "balanced") << " packed codec "
              << codec.bytes() << " bytes, setup_us " << elapsed(start) * 1e6 << '\n';
    const Raw repeated = rows.front();
    const std::array<std::pair<Raw, Raw>, 8> ranges{{
        {0, universe}, // audit both complete trees, not 2^24 point seeks
        {0, 0}, {1, 2}, {universe - 1, universe}, {repeated, repeated + 1},
        {repeated, repeated + 16}, {0xb4b400, 0xb4b500}, {0xb4b400, 0xb4d400}
    }};
    for (std::string layout : {"packed", "second", "cover"}) {
        auto path = tmp.path / layout;
        Database db(path);
        db.exec("PRAGMA page_size=4096; PRAGMA journal_mode=DELETE; PRAGMA synchronous=FULL;");
        const bool packed = layout != "cover", ordered = layout != "packed";
        auto data = rows;
        start = Clock::now();
        db.exec("BEGIN");
        if (packed)
            db.exec("CREATE TABLE samples(k INTEGER,id INTEGER,PRIMARY KEY(k,id)) WITHOUT ROWID");
        if (ordered)
            db.exec(packed ? "CREATE TABLE pairs(raw INTEGER,id INTEGER,PRIMARY KEY(raw,id)) WITHOUT ROWID"
                           : "CREATE TABLE pairs(raw INTEGER,id INTEGER,t INTEGER,PRIMARY KEY(raw,id)) WITHOUT ROWID;"
                             "CREATE INDEX by_mean ON pairs(t)");
        auto write = [&](bool replace) {
            // The update supplies both old and new triples, not a free lookup by id.
            auto change = [&](const char *insert, const char *erase, bool rank) {
                Statement put(db, insert);
                std::optional<Statement> drop;
                if (replace) drop.emplace(db, erase);
                auto key = [&](Raw raw) { return rank ? codec.pack(raw) : raw; };
                const auto end = replace ? replacements + 1 : data.size();
                for (unsigned id = replace ? 1 : 0; id < end; ++id) {
                    if (replace) {
                        drop->bind(1, key(rows[id]));
                        drop->bind(2, id);
                        drop->done();
                        require(sqlite3_changes(db.db) == 1, "missing old pair");
                    }
                    put.bind(1, key(data[id]));
                    put.bind(2, id);
                    if (!packed) put.bind(3, codec.summary(data[id]));
                    put.done();
                }
            };
            if (packed)
                change("INSERT INTO samples VALUES(?,?)", "DELETE FROM samples WHERE k=? AND id=?", true);
            if (ordered)
                change(packed ? "INSERT INTO pairs VALUES(?,?)" : "INSERT INTO pairs VALUES(?,?,?)",
                       "DELETE FROM pairs WHERE raw=? AND id=?", false);
            db.exec("COMMIT");
        };
        write(false);
        const double built = elapsed(start);
        std::cout << layout << " build_us " << built * 1e6 << " bytes " << std::filesystem::file_size(path);
        for (bool replace : {false, true}) {
            if (replace) {
                for (unsigned i = 1; i <= replacements; ++i) data[i] ^= 0x400001;
                start = Clock::now();
                db.exec("BEGIN");
                write(true);
                const double changed = elapsed(start);
                std::cout << " replace_us " << changed * 1e6 << " bytes " << std::filesystem::file_size(path)
                          << "\nlo width hits scan_us probe_us ordered_us\n";
            }
            db.exec("BEGIN");
            std::optional<Statement> scan, seek, range;
            if (packed) {
                scan.emplace(db, "SELECT k,id FROM samples ORDER BY k,id");
                seek.emplace(db, "SELECT id FROM samples WHERE k=? ORDER BY id");
            }
            if (ordered)
                range.emplace(db, "SELECT raw,id FROM pairs WHERE raw>=? AND raw<? ORDER BY raw,id");
            for (auto bounds : ranges) {
                const Raw lo = bounds.first, hi = bounds.second;
                std::vector<Record> truth;
                for (unsigned id = 0; id < data.size(); ++id)
                    if (lo <= data[id] && data[id] < hi) truth.emplace_back(data[id], id);
                std::sort(truth.begin(), truth.end());
                const bool audit = hi - lo == universe;
                const bool timed = replace && !audit;
                if (timed) std::cout << lo << ' ' << hi - lo << ' ' << truth.size();
                if (packed) {
                    ordered_read(truth, timed, [&](auto &out) {
                        auto cursor = codec.cursor();
                        fetch_rows(*scan, [&](auto s) {
                            Raw raw = cursor.unpack(sqlite3_column_int(s, 0));
                            if (lo <= raw && raw < hi) out.emplace_back(raw, sqlite3_column_int(s, 1));
                        });
                        std::sort(out.begin(), out.end());
                    });
                } else if (timed) std::cout << " - -";
                if (packed && !audit)
                    ordered_read(truth, timed, [&](auto &out) {
                        for (Raw raw = lo; raw < hi; ++raw) {
                            seek->bind(1, codec.pack(raw));
                            fetch_rows(*seek, [&](auto s) { out.emplace_back(raw, sqlite3_column_int(s, 0)); });
                        }
                    });
                if (ordered)
                    ordered_read(truth, timed, [&](auto &out) {
                        range->bind(1, lo);
                        range->bind(2, hi);
                        fetch_rows(*range, [&](auto s) {
                            out.emplace_back(sqlite3_column_int(s, 0), sqlite3_column_int(s, 1));
                        });
                    });
                if (timed) std::cout << (ordered ? "\n" : " -\n");
            }
            db.exec("COMMIT");
        }
    }
}

using Timings = std::array<std::array<std::array<std::vector<double>, 3>, 4>, 4>;
void study(const char *weight_name, Weights weights, unsigned stride, int repetitions) {
    Scratch tmp;
    auto codec_start = Clock::now();
    Codec codec(weights);
    const double setup = elapsed(codec_start);
    const auto rows = population(stride);
    std::array<std::vector<Raw>, 4> truth;
    std::array<Result, 4> oracle{};
    for (auto raw : rows) {
        unsigned t = codec.summary(raw);
        for (unsigned j = 0; j < targets.size(); ++j)
            if (t == targets[j]) {
                truth[j].push_back(raw);
                oracle[j].add(raw);
            }
    }
    constexpr unsigned full_matches_180 = 90927;
    if (stride == 1 && weights == Weights::morphic)
        require(truth.back().size() == full_matches_180, "reference T=180 output differs");
    std::vector<std::unique_ptr<Store>> stores;
    for (auto layout : layouts)
        stores.push_back(std::make_unique<Store>(layout, tmp, codec, rows));
    for (auto &store : stores) {
        for (unsigned j = 0; j < targets.size(); ++j) {
            std::vector<Raw> decoded;
            require(query(*store, codec, targets[j], Recover, &decoded) == oracle[j],
                    "checksum mismatch");
            std::sort(decoded.begin(), decoded.end());
            require(decoded == truth[j], "recovered values differ from direct filter");
        }
        store->db.exec(
            "BEGIN"); // equal read snapshot; statement time excludes opening a transaction
    }
    std::vector<std::tuple<int, int, int>> cases;
    for (int k = 0; k < 4; ++k)
        for (int j = 0; j < 4; ++j)
            for (int m = 0; m < 3; ++m)
                cases.emplace_back(k, j, m);
    std::mt19937 random(shuffle_seed);
    Timings times;
    for (int pass = -1; pass < repetitions; ++pass) {
        std::shuffle(cases.begin(), cases.end(), random);
        for (auto [k, j, m] : cases) {
            constexpr int seek_batch = 256, small_batch = 64, small_result = 256;
            const int batch = m == Seek ? seek_batch : (oracle[j].count < small_result ? small_batch : 1);
            const auto start = Clock::now();
            for (int i = 0; i < batch; ++i) {
                const Result got = query(*stores[k], codec, targets[j], m);
                if (m == Recover)
                    require(got == oracle[j], "timed result differs");
                else
                    require(got.count ==
                                (m == Seek ? uint64_t(!truth[j].empty()) : oracle[j].count),
                            "wrong query cardinality");
            }
            const double us = elapsed(start) * 1e6 / batch;
            if (pass >= 0)
                times[k][j][m].push_back(us);
        }
    }
    std::cout << "{\"weights\":" << json(weight_name) << ",\"rows\":" << rows.size()
              << ",\"codec_bytes\":" << codec.bytes() << ",\"codec_setup_seconds\":" << setup
              << ",\"stores\":[";
    for (int k = 0; k < 4; ++k) {
        auto &s = *stores[k];
        s.db.exec("COMMIT");
        if (k)
            std::cout << ',';
        std::cout << "{\"name\":" << json(name(s.layout)) << ",\"file_bytes\":" << s.bytes
                  << ",\"build_seconds\":" << s.build << ",\"recover_plan\":" << json(s.plan)
                  << "}";
    }
    std::cout << "],\"queries\":[";
    for (int j = 0; j < 4; ++j) {
        if (j)
            std::cout << ',';
        std::cout << "{\"target\":" << targets[j] << ",\"matches\":" << oracle[j].count
                  << ",\"timings_us\":{";
        for (int k = 0; k < 4; ++k) {
            if (k)
                std::cout << ',';
            std::cout << json(name(layouts[k])) << ":{";
            for (int m = 0; m < 3; ++m) {
                auto &v = times[k][j][m];
                std::sort(v.begin(), v.end());
                auto q = [&](size_t n) { return v[(v.size() - 1) * n / 4]; };
                if (m)
                    std::cout << ',';
                std::cout << json(method_name(m)) << ":[" << q(1) << ',' << q(2) << ',' << q(3)
                          << "]";
            }
            std::cout << "}";
        }
        std::cout << "}}";
    }
    std::cout << "]}" << std::flush;
}

int main(int argc, char **argv) {
    try {
        bool smoke = argc == 2 && std::string(argv[1]) == "--smoke";
        if (argc == 2 && std::string(argv[1]) == "--changed") {
            changed_study();
            return 0;
        }
        if (argc == 2 && std::string(argv[1]) == "--probe") {
            probe_study();
            return 0;
        }
        if (argc == 2 && std::string(argv[1]) == "--reuse") {
            reuse_study();
            return 0;
        }
        if (argc == 2 && std::string(argv[1]) == "--ordered") {
            ordered_study(false);
            ordered_study(true);
            return 0;
        }
        require(argc == 1 || smoke, "usage: index_benchmark [--smoke|--changed|--probe|--reuse|--ordered]");
        const int reps = smoke ? 3 : measured_passes;
        std::cout << std::setprecision(8) << "{\"sqlite\":" << json(sqlite3_libversion())
                  << ",\"compiler\":" << json(__VERSION__) << ",\"repetitions\":" << reps
                  << ",\"studies\":[";
        constexpr unsigned smoke_stride = 4096;
        if (smoke)
            study("morphic", Weights::morphic, smoke_stride, reps);
        else {
            study("morphic", Weights::morphic, 1, reps);
            std::cout << ",\n";
            study("half", Weights::half, 1, reps);
            std::cout << ",\n";
            study("morphic", Weights::morphic, sparse_stride, reps);
            std::cout << ",\n";
            study("half", Weights::half, sparse_stride, reps);
        }
        std::cout << "]}\n";
    } catch (const std::exception &e) {
        std::cerr << e.what() << '\n';
        return 1;
    }
}
