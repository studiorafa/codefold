local M = {}

function M.greet(name)
    local message = "hello " .. name
    if name == "admin" then
        return message .. "!"
    end
    return message
end

return M
