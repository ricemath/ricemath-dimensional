% Measured inputs: scalar structs with value and std_dev mixed with plain numbers.
% Copyright (c) 2026 Kevin J. Rice

%!function rows = reference_rows()
%!    path = fullfile('tests', 'data', 'uncertain_reference.tsv');
%!    handle = fopen(path);
%!    rows = {};
%!    line = fgetl(handle);
%!    while ischar(line)
%!        if ~isempty(line) && line(1) ~= '#'
%!            rows{end + 1} = strsplit(line, "\t"); %#ok<AGROW>
%!        end
%!        line = fgetl(handle);
%!    end
%!    fclose(handle);
%!endfunction

%!function out = numbers(text)
%!    out = cellfun(@str2double, strsplit(text, ','));
%!endfunction

%!function out = call_mixed(name, values, devs, pattern)
%!    args = cell(1, numel(values));
%!    for index = 1:numel(values)
%!        if devs(index) > 0 || pattern(index)
%!            args{index} = struct('value', values(index), 'std_dev', devs(index));
%!        else
%!            args{index} = values(index);
%!        end
%!    end
%!    out = ricemath.dimensional.(name)(args{:});
%!endfunction

%!test
%! % Given the reference rows, mixed numbers and structs match value, std_dev and gradient.
%! rows = reference_rows();
%! checked = 0;
%! for index = 1:numel(rows)
%!     row = rows{index};
%!     if str2double(row{4}) ~= 0
%!         continue
%!     end
%!     name = row{1}(strfind(row{1}, '::') + 2:end);
%!     values = numbers(row{2});
%!     devs = numbers(row{3});
%!     tol = str2double(row{7});
%!     for pattern = {false(size(values)), mod(1:numel(values), 2) == 0}
%!         out = call_mixed(name, values, devs, pattern{1});
%!         expected_grad = numbers(row{5});
%!         expected_sd = str2double(row{6});
%!         assert(out.std_dev, expected_sd, -tol);
%!         assert(out.gradient, expected_grad, -tol);
%!         args = num2cell(values);
%!         assert(out.value, ricemath.dimensional.(name)(args{:}));
%!     end
%!     checked = checked + 1;
%! end
%! assert(checked > 40);

%!test
%! % Given plain numbers, the result is the plain double.
%! assert(class(ricemath.dimensional.mach(3, 2)), 'double');
%! assert(ricemath.dimensional.mach(3, 2), 1.5);

%!test
%! % Given exact inputs in struct form, std_dev is zero and the value is plain.
%! out = ricemath.dimensional.mach(struct('value', 3, 'std_dev', 0), 2);
%! assert(out.std_dev, 0);
%! assert(out.value, 1.5);
%! assert(out.gradient, [0.5, -0.75]);

%!test
%! % Given independent inputs including a temperature difference, variance is the gradient sum.
%! dt = struct('value', 10, 'std_dev', 0.5);
%! out = ricemath.dimensional.grashof(9.8, struct('value', 0.003, 'std_dev', 0.0001), dt, ...
%!                                    0.2, 1.5e-5);
%! devs = [0, 0.0001, 0.5, 0, 0];
%! assert(out.std_dev ^ 2, sum((out.gradient .* devs) .^ 2), -1e-12);

%!test
%! % Given a struct array, the gateway rejects it.
%! array = struct('value', {1, 2}, 'std_dev', {0, 0});
%! try
%!     ricemath.dimensional.mach(array, 2);
%!     error('test:missing', 'Expected an exception');
%! catch fault
%!     assert(fault.identifier, 'ricemath:dimensional:invalid_input');
%! end

%!test
%! % Given an invalid deviation, the error names std_dev.
%! for bad = [-1, Inf, NaN]
%!     [out, err] = ricemath.dimensional.mach(struct('value', 3, 'std_dev', bad), 2);
%!     assert(isempty(out));
%!     assert(err.field, 'std_dev');
%! end

%!test
%! % Given an invalid nominal point, the core reason is kept.
%! [out, err] = ricemath.dimensional.mach(struct('value', 3, 'std_dev', 0.1), 0);
%! assert(isempty(out));
%! assert(err.field, 'c');
%! assert(err.reason, 'must be finite and greater than 0');

%!test
%! % Given an interval that leaves the range, the full result and the near_limit warning come.
%! lastwarn('');
%! out = ricemath.dimensional.mach(3, struct('value', 1, 'std_dev', 0.6));
%! [~, id] = lastwarn();
%! assert(id, 'ricemath:dimensional:near_limit');
%! assert(isfinite(out.std_dev));
%! assert(out.value, 3);

%!test
%! % Given a pole inside the interval, the only output is unavailable and the reason is kept.
%! [out, err] = ricemath.dimensional.eckert(1, 1, struct('value', 0.001, 'std_dev', 0.01));
%! assert(isempty(out));
%! assert(~isempty(strfind(err.reason, 'zero pole')));

%!test
%! % Given all-exact struct inputs, std_dev is zero and finite.
%! out = ricemath.dimensional.eckert(struct('value', 1, 'std_dev', 0), 2, 3);
%! assert(out.std_dev, 0);
%! assert(out.value, ricemath.dimensional.eckert(1, 2, 3));
