---@meta

--- Add files to the `DhNbtInterfaceCpp` info poll.
--- @param ... string
--- @return table "the table that contains the uuids."
function add_file(...) end

--- Set the global setting.
--- @param key string
--- | "IgnoreExtension"
--- | "IgnoreAirList"
--- @param value boolean|number
function set_global(key, value) end

--- Get all uuids of the type
--- @param type string
--- @return table "Table of the uuids"
function get_all_uuid(type) end

--- Get all the description of the type and uuids
--- @param type string
--- @param uuids table
--- @return table "Table of the descriptions"
function get_all_description(type, uuids) end
