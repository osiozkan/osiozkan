-- osisub Lua ön yükleme: betik ortamı, include, aegisub.log.
local G = _G
local N = __osisub_native
__osisub_native = nil
-- PT.PreciseTimer karşılığı için duvar saati
package.loaded["osisub.time"] = { clock = N.clock, sleep = N.sleep }
-- SubInspector.Inspector karşılığı için libass çizici
package.loaded["osisub.render"] = { bounds = N.render_bounds }
-- osisub'a özgü API (Aegisub'da yok): require "osisub"
package.loaded["osisub"] = {
  version = N.version,
  tags = { clean = N.tags_clean, strip_notes = N.tags_strip_notes, lint = N.tags_lint, visible = N.visible_text },
  text = {
    upper = function(t, tr) return N.case(t, "upper", tr) end,
    lower = function(t, tr) return N.case(t, "lower", tr) end,
    title = function(t, tr) return N.case(t, "title", tr) end,
    sentence = function(t, tr) return N.case(t, "sentence", tr) end,
    balance = N.balance, unbreak = N.unbreak, tr_fix = N.tr_fix,
  },
  furigana = { strip = N.furigana_strip, has = N.furigana_has },
  qc = N.qc,
  romaji_to_kana = N.romaji_to_kana,
  time = { format = N.time_format, parse = N.time_parse, clock = N.clock, sleep = N.sleep },
  render = package.loaded["osisub.render"],
}

function __new_script_env(script_dir)
  -- Aegisub'da her betiğin kendi global tablosu vardır: rawget(_G, "aegisub"), pairs(_G) ve
  -- setmetatable(_G, …) (strict kipi) çalışsın diye globaller ortama kopyalanır; sonradan
  -- eklenenler (require "re" gibi) __index ile görünür.
  local env = {}
  for k, v in pairs(G) do env[k] = v end
  setmetatable(env, { __index = G })
  env._G = env
  -- Aegisub'da her betiğin kendi durumu var: loadstring/load ile derlenen kod betiğin
  -- globallerini görür (ör. loadstring("return helper()")). Burada ortam vekil tablosu olduğu
  -- için derlenen parçaya betik ortamı verilir.
  env.loadstring = function(src, name)
    local f, err = loadstring(src, name)
    if f then setfenv(f, env) end
    return f, err
  end
  env.load = function(chunk, name, mode, fenv)
    local f, err = load(chunk, name, mode, fenv)
    if f and fenv == nil then setfenv(f, env) end
    return f, err
  end
  env.dofile = function(path)
    local f = assert(loadfile(path))
    setfenv(f, env)
    return f()
  end
  env.include = function(name)
    local src, chunk = N.find_include(name, script_dir)
    local f, err = loadstring(src, "@" .. chunk)
    if not f then error(err, 0) end
    setfenv(f, env)
    return f()
  end
  return env
end

-- Aegisub gibi: izleme düzeyinden (varsayılan 3) yüksek iletiler gösterilmez.
-- 0 ölümcül, 1 hata, 2 uyarı, 3 ileti, 4 ayrıntı, 5 izleme. OSISUB_TRACE_LEVEL ile değiştirilir.
__osisub_trace_level = tonumber(os.getenv("OSISUB_TRACE_LEVEL") or "") or 3
function aegisub.log(...)
  local n = select('#', ...)
  local args = { ... }
  local level = 0
  if type(args[1]) == "number" and n > 1 then
    level = args[1]
    table.remove(args, 1)
    n = n - 1
  end
  if level > __osisub_trace_level then return end
  local msg
  if n > 1 then
    -- Aegisub: iki ve daha çok bağımsız değişkende string.format (nil'ler dahil; %s nil yazar)
    for i = 2, n do if args[i] == nil then args[i] = "nil" end end
    msg = string.format(tostring(args[1]), unpack(args, 2, n))
  else
    msg = tostring(args[1] == nil and "" or args[1])
  end
  N.log(level, msg)
end
-- Aegisub: aegisub.debug.out(seviye?, biçim, ...) aegisub.log ile aynı anlambilime sahiptir.
aegisub.debug = { out = aegisub.log }

package.preload["aegisub.util"] = function()
  local src, chunk = N.find_include("utils.lua", "")
  local env = setmetatable({}, { __index = G })
  local f = assert(loadstring(src, "@" .. chunk))
  setfenv(f, env)
  f()
  return env.util
end
-- Aegisub'ın include/re.lua, unicode.lua, lfs.lua, clipboard.lua kısa adları modülü global de yapar
-- (`require "re"` sonrası `re.sub` çağıran eski betikler); "aegisub.*" adları yapmaz.
local function global_module(name, get)
  return function() local m = get(); G[name] = m; return m end
end
package.preload["re"] = global_module("re", function() return aegisub.__re end)
package.preload["aegisub.re"] = function() return aegisub.__re end
package.preload["unicode"] = global_module("unicode", function() return aegisub.__unicode end)
package.preload["aegisub.unicode"] = function() return aegisub.__unicode end
package.preload["aegisub.clipboard"] = function() return aegisub.__clipboard end
package.preload["lfs"] = global_module("lfs", function() return aegisub.__lfs end)
package.preload["clipboard"] = global_module("clipboard", function() return aegisub.__clipboard end)
-- Yerel (Rust) işlevlerin hataları Lua'ya userdata olarak gelir ("runtime error: …" + iz):
-- Aegisub'da düz dizedir (betikler `"Hata: " .. err` ya da err:match yapar). pcall/xpcall/
-- coroutine.resume hata değerini temiz dizeye çevirir.
local function clean_err(e)
  if type(e) == "userdata" then
    local s = tostring(e)
    s = s:gsub("^runtime error: ", ""):gsub("^callback error: ", "")
    s = s:gsub("\nstack traceback:.*$", "")
    return s
  end
  return e
end
local real_pcall, real_xpcall, real_resume = pcall, xpcall, coroutine.resume
local function pfix(ok, ...)
  if ok then return true, ... end
  return false, clean_err((...))
end
function pcall(f, ...) return pfix(real_pcall(f, ...)) end
function xpcall(f, h, ...)
  return real_xpcall(f, function(e) return h(clean_err(e)) end, ...)
end
coroutine.resume = function(co, ...) return pfix(real_resume(co, ...)) end

-- require ile yüklenen include dosyaları (karaskel.lua → include("utils.lua")) için genel include;
-- betiklerin kendi include'u ortamlarında ayrıca tanımlıdır.
function include(name)
  local src, chunk = N.find_include(name, "")
  local f, err = loadstring(src, "@" .. chunk)
  if not f then error(err, 0) end
  return f()
end
-- aegisub.argcheck (Aegisub include/aegisub/argcheck.moon): check'tür tanımı' (işlev) → işlev.
-- Tür denetimi yapılmaz (yalnız hata iletisi kalitesini etkiler), işlev olduğu gibi döner.
package.preload["aegisub.argcheck"] = function()
  return function(spec) return function(f) return f end end
end
package.preload["utf8"] = function()
  local src, chunk = N.find_include("utf8.lua", "")
  local f = assert(loadstring(src, "@" .. chunk))
  return f()
end

-- require: gömülü modüller (lpeg, moonscript.*) ve include klasörlerindeki .lua/.moon modülleri.
-- Aegisub gibi .moon dosyaları MoonScript ile derlenip yüklenir.
local moon_maps = {}
function __osisub_moon_to_lua(src, chunk)
  local moon = require("moonscript.base")
  -- LuLPeg desen önbelleği derlenmiş eşleyicileri dilbilgileri arasında paylaşır: aynı durumda ikinci
  -- MoonScript derlemesi öncekinin kurallarını/girinti yığınını kullanıp bozuluyordu (C LPeg'de yok)
  local ok, lpeg = pcall(require, "lpeg")
  if ok and type(lpeg) == "table" and lpeg.resetptcache then lpeg.resetptcache() end
  local code, ltable = moon.to_lua(src)
  if not code then error(chunk .. ": " .. tostring(ltable), 0) end
  moon_maps[chunk] = { lines = ltable, src = src }
  return code
end
-- Hata iletilerindeki "dosya.moon:<lua satırı>" konumlarını .moon kaynak satırına çevirir.
function __osisub_moon_rewrite(msg)
  if next(moon_maps) == nil then return msg end
  return (msg:gsub("([^%s\"'@]*%.moon):(%d+):", function(file, n)
    local m = moon_maps[file]
    if not m then return nil end
    n = tonumber(n)
    for i = n, 0, -1 do
      local pos = m.lines[i]
      if pos then
        local _, nl = m.src:sub(1, pos):gsub("\n", "")
        return file .. ":" .. (nl + 1) .. ":"
      end
    end
    return nil
  end))
end
local function searcher(name)
  local src = N.embedded_module(name)
  if src then
    local f, err = loadstring(src, "@osisub/" .. name)
    if not f then error(err, 0) end
    return f
  end
  local s, path = N.find_module(name)
  if not s then
    local fb = N.fallback_module(name)
    if fb then
      local f, err = loadstring(fb, "@osisub/" .. name)
      if not f then error(err, 0) end
      return f
    end
    -- Aegisub'da automation/include package.path'tedir: require "karaskel", "utils", "cleantags"…
    local inc = ({ karaskel = 1, utils = 1, cleantags = 1, unicode = 1, utf8 = 1, ["karaskel-auto4"] = 1, ["utils-auto4"] = 1 })[name]
    if inc then
      local ok, src2, chunk = pcall(N.find_include, name .. ".lua", "")
      if ok and src2 then
        local f, err = loadstring(src2, "@" .. chunk)
        if not f then error(err, 0) end
        return f
      end
    end
    return "\n\tosisub include klasörlerinde yok: " .. name
  end
  if path:sub(-5) == ".moon" then s = __osisub_moon_to_lua(s, path) end
  local f, err = loadstring(s, "@" .. path)
  if not f then error(err, 0) end
  return f
end
table.insert(package.loaders, 2, searcher)

-- LuaJIT'te ipairs(userdata) hata verir; `subs` üzerinde yinelemeyi de destekle.
local real_ipairs = ipairs
function ipairs(t)
  if type(t) == "userdata" then
    -- #t ile sınırla: sondan bir fazlasını okumak Aegisub'da hata olan erişimdir (yanlış uyumluluk uyarısı verirdi)
    return function(_, i)
      i = i + 1
      if i > #t then return nil end
      local v = t[i]
      if v ~= nil then return i, v end
    end, t, 0
  end
  return real_ipairs(t)
end

-- Aegisub unicode modülü: charwidth/chars (bayt tabanlı UTF-8, Aegisub ile aynı)
do
  local u = aegisub.__unicode
  if u then
    function u.charwidth(s, i)
      local b = s:byte(i or 1)
      if not b then return 1
      elseif b < 128 then return 1
      elseif b < 224 then return 2
      elseif b < 240 then return 3
      else return 4 end
    end
    function u.chars(s)
      local curchar, i = 0, 1
      return function()
        if i > #s then return nil end
        local j = i
        curchar = curchar + 1
        i = i + u.charwidth(s, i)
        return s:sub(j, i - 1), curchar
      end
    end
  end
end
