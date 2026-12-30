-- One GCRA check. KEYS[1] holds the key's theoretical arrival time (TAT), in microseconds of the
-- server's clock. ARGV: the emission interval in microseconds, burst, cost.
-- Returns {1, remaining, reset_after} when allowed, {0, retry_after} when denied, in microseconds.
--
-- Every time is a whole number of microseconds, which Lua's numbers hold exactly, so no rounding
-- denies the last unit of a burst.
local time = redis.call('TIME')
local now = tonumber(time[1]) * 1000000 + tonumber(time[2])
local interval = tonumber(ARGV[1])
local tolerance = interval * tonumber(ARGV[2])
local tat = tonumber(redis.call('GET', KEYS[1])) or now
local new_tat = math.max(tat, now) + interval * tonumber(ARGV[3])
local reset_after = new_tat - now

if reset_after > tolerance then
  return {0, reset_after - tolerance}
end

redis.call('SET', KEYS[1], string.format('%.0f', new_tat), 'PX', math.ceil(reset_after / 1000))
return {1, math.floor((tolerance - reset_after) / interval), reset_after}
