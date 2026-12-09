--- @since 1.3.0
--- @sync entry
-- Pairee — hash-check
-- Verify file checksums without leaving the panels:
--   * copy    : copy the hash of the file under the cursor to the clipboard
--   * compare : compare the file under the cursor with a hash you paste
--   * verify  : check every file listed in a checksum file (SHA256SUMS,
--               *.sha256, *.md5, BSD "SHA256 (file) = ..." lines too) and
--               show the result in the Quick View of that file.
-- Hashes are computed by the system tools (sha256sum & co. on Linux,
-- shasum / md5 on macOS and the BSDs, certutil on Windows), declared under
-- `[permissions] commands`, so the plugin must be trusted.

local M = {}

local ALGOS = {
    md5    = { hex = 32,  gnu = "md5sum",    shasum = nil, certutil = "MD5" },
    sha1   = { hex = 40,  gnu = "sha1sum",   shasum = "1", certutil = "SHA1" },
    sha256 = { hex = 64,  gnu = "sha256sum", shasum = "256", certutil = "SHA256" },
    sha384 = { hex = 96,  gnu = "sha384sum", shasum = "384", certutil = "SHA384" },
    sha512 = { hex = 128, gnu = "sha512sum", shasum = "512", certutil = "SHA512" },
}

local BY_LENGTH = {}
for name, a in pairs(ALGOS) do
    BY_LENGTH[a.hex] = name
end

-- First line of a Lua error, without the traceback mlua appends.
local function short_err(e)
    local line = tostring(e):match("^[^\n]*") or ""
    return (line:gsub("^runtime error: ", ""))
end

local function notify(key, vars, level)
    pairee.app.notify("hash-check", pairee.t(key, vars), level or "info")
end

local function family()
    local os_name = pairee.rt.os or ""
    if pairee.rt.family == "windows" then
        return "windows"
    elseif os_name == "macos" or os_name:find("bsd") then
        return "bsd"
    end
    return "gnu"
end

-- The program and arguments that print the `algo` hash of `path`.
local function hash_command(algo, path)
    local a = ALGOS[algo]
    local fam = family()
    if fam == "windows" then
        return "certutil", { "-hashfile", path, a.certutil }
    elseif fam == "bsd" then
        if algo == "md5" then
            return "md5", { "-q", path }
        end
        return "shasum", { "-a", a.shasum, "--", path }
    end
    return a.gnu, { "--", path }
end

-- Returns the lowercase hex hash of `path`, or nil and an error text.
local function file_hash(algo, path)
    local cmd, args = hash_command(algo, path)
    local ok, out = pcall(pairee.fs.spawn, cmd, args)
    if not ok then
        return nil, pairee.t("msg.tool_failed", { tool = cmd, err = short_err(out) })
    end
    if out.status ~= 0 then
        local err = (out.stderr or ""):gsub("%s+$", "")
        return nil, err ~= "" and err or pairee.t("msg.tool_status", { tool = cmd, status = tostring(out.status) })
    end
    -- certutil prints the hash on its second line, sometimes with spaces.
    local text = out.stdout or ""
    if cmd == "certutil" then
        local line = select(2, text:match("([^\n]*)\n([^\n]*)")) or ""
        text = line:gsub("%s", "")
    end
    local hex = text:match("^%s*(%x+)")
    if not hex or #hex ~= ALGOS[algo].hex then
        return nil, pairee.t("msg.bad_output", { tool = cmd })
    end
    return hex:lower()
end

-- The regular local file under the cursor, or nil after saying why not.
local function hovered_file()
    local active = pairee.cx.active
    if not active.url.is_regular then
        notify("msg.local_only", nil, "warn")
        return nil
    end
    local f = active.hovered
    if not f or f.is_dir or f.name == ".." then
        notify("msg.no_file", nil, "warn")
        return nil
    end
    return f
end

local function show_case(hex)
    if pairee.settings.uppercase then
        return hex:upper()
    end
    return hex
end

---------------------------------------------------------------------------
-- copy
---------------------------------------------------------------------------

local function cmd_copy()
    local f = hovered_file()
    if not f then return end
    local algo = tostring(pairee.settings.algorithm or "sha256"):lower()
    if not ALGOS[algo] then
        notify("msg.bad_algorithm", { algo = algo }, "error")
        return
    end
    local hex, err = file_hash(algo, tostring(f.path))
    if not hex then
        notify("msg.hash_failed", { file = f.name, err = err }, "error")
        return
    end
    local ok, cerr = pairee.clipboard(show_case(hex))
    if ok then
        notify("msg.copied", { algo = algo:upper(), file = f.name, hash = show_case(hex) })
    else
        notify("msg.copy_failed", { hash = show_case(hex), err = short_err(cerr) }, "warn")
    end
end

---------------------------------------------------------------------------
-- compare
---------------------------------------------------------------------------

-- Accepts "abc...", "SHA256:abc...", "abc...  file.iso" and spaces in groups.
local function normalize_expected(text)
    text = (text or ""):gsub("^%s+", ""):gsub("%s+$", "")
    text = text:gsub("^%a[%w%-]*:", "")
    local first = text:match("^(%x[%x%s]*%x)") or text:match("^(%x+)")
    if not first then return nil end
    local hex = first:gsub("%s", ""):lower()
    if not BY_LENGTH[#hex] then
        -- "hash  name": keep only the first word.
        hex = (text:match("^(%x+)") or ""):lower()
    end
    if BY_LENGTH[#hex] then return hex end
    return nil
end

local function cmd_compare()
    local f = hovered_file()
    if not f then return end
    local answer = pairee.input({ title = pairee.t("msg.compare_title", { file = f.name }), value = "" })
    if not answer or not answer.value or answer.value == "" then
        return
    end
    local expected = normalize_expected(answer.value)
    if not expected then
        notify("msg.not_a_hash", nil, "warn")
        return
    end
    local algo = BY_LENGTH[#expected]
    local hex, err = file_hash(algo, tostring(f.path))
    if not hex then
        notify("msg.hash_failed", { file = f.name, err = err }, "error")
        return
    end
    if hex == expected then
        notify("msg.match", { algo = algo:upper(), file = f.name })
    else
        notify("msg.mismatch", { algo = algo:upper(), file = f.name, expected = expected, actual = hex }, "error")
    end
end

---------------------------------------------------------------------------
-- verify
---------------------------------------------------------------------------

local function algo_from_name(name)
    local lower = name:lower()
    for algo in pairs(ALGOS) do
        if lower:find(algo, 1, true) then
            return algo
        end
    end
    return nil
end

-- GNU sha256sum escapes names with "\" when they hold "\" or a newline.
local function unescape_gnu(name)
    return (name:gsub("\\(.)", function(c)
        if c == "n" then return "\n" end
        return c
    end))
end

-- Entries of a checksum list: { algo, hex, name }.
local function parse_list(text, default_algo)
    local entries, skipped = {}, 0
    for raw in (text .. "\n"):gmatch("([^\n]*)\n") do
        local line = raw:gsub("\r$", "")
        if line:match("^%s*$") or line:match("^%s*#") or line:match("^%s*;") then
            -- blank or comment
        else
            local tag, name, hex = line:match("^(%w+)%s*%((.+)%)%s*=%s*(%x+)%s*$")
            local algo
            if tag then
                algo = tag:lower():gsub("%-", "")
            else
                local escaped = line:sub(1, 1) == "\\"
                if escaped then line = line:sub(2) end
                hex, name = line:match("^(%x+)%s[%s%*]?(.+)$")
                if name and escaped then name = unescape_gnu(name) end
                algo = hex and (BY_LENGTH[#hex] or default_algo)
            end
            if hex and name and ALGOS[algo] and #hex == ALGOS[algo].hex then
                entries[#entries + 1] = { algo = algo, hex = hex:lower(), name = name }
            else
                skipped = skipped + 1
            end
        end
    end
    return entries, skipped
end

local function join(dir, name)
    if name:sub(1, 1) == "/" or name:match("^%a:[\\/]") then
        return name
    end
    name = name:gsub("^%./", "")
    local sep = pairee.rt.family == "windows" and "\\" or "/"
    if dir:sub(-1) == "/" or dir:sub(-1) == "\\" then
        return dir .. name
    end
    return dir .. sep .. name
end

local function render(list_name, results, counts, skipped)
    local ui = pairee.ui
    local colors = { ok = "green", failed = "red", missing = "yellow", error = "red" }
    local rows = {}
    for _, r in ipairs(results) do
        rows[#rows + 1] = ui.Row({
            ui.Span(pairee.t("status." .. r.status)):fg(colors[r.status]),
            r.name,
            r.detail or "",
        })
    end
    local summary = ui.Paragraph(pairee.t("msg.summary", {
        list = list_name,
        ok = tostring(counts.ok),
        failed = tostring(counts.failed),
        missing = tostring(counts.missing),
        errors = tostring(counts.error),
        skipped = tostring(skipped),
    })):wrap(ui.Wrap.YES)
    local table_widget = ui.Table(rows)
        :header({ pairee.t("header.status"), pairee.t("header.file"), pairee.t("header.detail") })
        :widths({ ui.Constraint.Length(9), ui.Constraint.Percentage(45), ui.Constraint.Fill(1) })
    return ui.Layout()
        :direction(ui.Layout.VERTICAL)
        :constraints({ ui.Constraint.Length(2), ui.Constraint.Fill(1) })
        :children({ summary, table_widget })
end

-- Size and modification time of a list, so an old report is not shown
-- for a list that changed since.
local function list_stamp(f)
    local cha = f.cha
    if not cha then return "" end
    return tostring(cha.len) .. ":" .. tostring(cha.mtime)
end

local function cmd_verify()
    local f = hovered_file()
    if not f then return end
    local path = tostring(f.path)
    local ok, text = pcall(pairee.fs.read, path)
    if not ok or type(text) ~= "string" then
        notify("msg.read_failed", { file = f.name, err = short_err(text) }, "error")
        return
    end
    local entries, skipped = parse_list(text, algo_from_name(f.name))
    if #entries == 0 then
        notify("msg.not_a_list", { file = f.name }, "warn")
        return
    end
    local limit = tonumber(pairee.settings.max_entries) or 1000
    local dir = tostring(pairee.cx.active.cwd)
    local results = {}
    local counts = { ok = 0, failed = 0, missing = 0, error = 0 }
    for i, e in ipairs(entries) do
        if i > limit then
            skipped = skipped + (#entries - limit)
            break
        end
        local target = join(dir, e.name)
        local status, detail
        if not pairee.fs.exists(target) then
            status = "missing"
        else
            local hex, err = file_hash(e.algo, target)
            if not hex then
                status, detail = "error", err
            elseif hex == e.hex then
                status, detail = "ok", e.algo:upper()
            else
                status = "failed"
                detail = pairee.t("msg.got", { actual = hex })
            end
        end
        counts[status] = counts[status] + 1
        results[#results + 1] = { status = status, name = e.name, detail = detail }
    end
    -- Problems first, then the files that matched.
    local order = { failed = 1, error = 2, missing = 3, ok = 4 }
    table.sort(results, function(a, b)
        if order[a.status] ~= order[b.status] then
            return order[a.status] < order[b.status]
        end
        return a.name < b.name
    end)
    -- Keep the last report: any dialog (the notification below included)
    -- rebuilds the Quick View, and then `peek` shows the report again.
    local stamp = list_stamp(f)
    local saved, serr = pairee.state.set("report", {
        path = path, stamp = stamp, list = f.name,
        results = results, counts = counts, skipped = skipped,
    })
    if not saved then
        pairee.log.warn("hash-check: cannot keep the report: " .. tostring(serr))
    end
    local shown, err = pairee.preview_widget({ file = path }, render(f.name, results, counts, skipped))
    if not shown then
        pairee.log.warn("hash-check: cannot show the report: " .. tostring(err))
    end
    local bad = counts.failed + counts.missing + counts.error
    notify(bad == 0 and "msg.all_ok" or "msg.some_bad", {
        ok = tostring(counts.ok),
        bad = tostring(bad),
        total = tostring(#results),
    }, bad == 0 and "info" or "error")
end

-- Quick View: the last report of `verify` for this list, if the list has
-- not changed since. Any other file keeps the built-in preview.
function M:peek(job)
    local report = pairee.state.get("report")
    if type(report) ~= "table" or report.path ~= tostring(job.file.path) then
        return nil
    end
    if report.stamp ~= list_stamp(job.file) then
        return nil
    end
    return render(report.list, report.results or {}, report.counts or {}, report.skipped or 0)
end

function M:entry(args)
    local id = args and args.command
    if id == "copy" then
        cmd_copy()
    elseif id == "compare" then
        cmd_compare()
    elseif id == "verify" then
        cmd_verify()
    end
end

return M
