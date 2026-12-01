local file1 = "/home/dream_he/litematic/schematics/Station/S.litematic"
local file2 = "/home/dream_he/litematic/schematics/Station/Station2.3.1-generic.litematic"
local uuid = add_file(file1, file2)
local table = get_all_uuid("DhNbtInterfaceCpp")
for i, v in ipairs(table) do
    print(v)
end
local descriptions = get_all_description("DhNbtInterfaceCpp", uuid)
for i, v in ipairs(descriptions) do
    print(i, v)
end
