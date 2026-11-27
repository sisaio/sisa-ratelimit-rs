-- One GCRA check. KEYS[1] holds the key's theoretical arrival time (TAT), in milliseconds of the
-- server's clock. ARGV: period_ms, limit, burst, cost.
-- Returns {1, remaining, reset_after_ms} when allowed, {0, retry_after_ms} when denied.
local time = redis.call('TIME')
local now = tonumber(time[1]) * 1000 + math.floor(tonumber(time[2]) / 1000)
local interval = tonumber(ARGV[1]) / tonumber(ARGV[2])
local tolerance = interval * tonumber(ARGV[3])
local tat = tonumber(redis.call('GET', KEYS[1])) or now
local new_tat = math.max(tat, now) + interval * tonumber(ARGV[4])
local allow_at = new_tat - tolerance
if now < allow_at then
  return {0, math.ceil(allow_at - now)}
end
local reset_after = math.ceil(new_tat - now)
redis.call('SET', KEYS[1], string.format('%.3f', new_tat), 'PX', reset_after)
return {1, math.max(0, math.floor((tolerance - (new_tat - now)) / interval)), reset_after}
