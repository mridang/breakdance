require 'json'
j=JSON.parse(File.read("out.json"))
puts j["rbs"].select{|x|x["error"]}.map{|x|x.to_s[0,300]}
ms=j["yard"].flat_map{|x|x["methods"]}
puts ms.select{|m|m["params"].any?{|p|p["name"] =~ /[:*&]/}}.first(2).map{|m|[m["path"],m["params"]].inspect}
puts j["yard"].select{|x|x["kind"]=="module"}.first(1).inspect[0,300]
puts ms.count{|m|m["docstring"] =~ /deprecated/i}
puts j["yard"].select{|x|x["prepends"].any?||x["extends"].any?||x["includes"].any?}.size
# trim
y=j["yard"]; keep=y.select{|x|x["path"] =~ /Zitadel::Client::(Auth|Errors)|UserServiceApi$|ApiClient$|Configuration$/}
y2=y.select{|x| x["path"]=~/Auth::(OAuthAuthenticatorBuilder|ZitadelAccessToken)|Errors::ApiError/ || %w[Zitadel::Client::Api::SessionServiceApi Zitadel::Client::ApiClient Zitadel::Client::Zitadel].include?(x["path"])}
r=j["rbs"]; r2=r.select{|x| (x["name"]||"")=~/Auth::(OAuthAuthenticatorBuilder|ZitadelAccessToken)|Errors::ApiError|SessionServiceApi$|::ApiClient$|Client::Zitadel$/ || x["error"]}
o=j.merge("yard"=>y2,"rbs"=>r2,"_sample_note"=>"subset of full output #{File.size('out.json')} bytes: #{y.size} yard objs, #{r.size} rbs decls; entries unmodified")
File.write("sample.json",JSON.pretty_generate(o)); puts File.size("sample.json")
