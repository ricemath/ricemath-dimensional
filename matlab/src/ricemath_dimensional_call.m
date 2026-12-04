function out = ricemath_dimensional_call(name, varargin)
    % RICEMATH_DIMENSIONAL_CALL Broadcast real arrays and call the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    if isempty(varargin) || isstruct(varargin{1}) || any(strcmp(name, {'rational_new', 'catalog'}))
        out = ricemath_dimensional_mex(name, varargin{:});
        return
    end
    use_single = any(cellfun(@(value) isa(value, 'single'), varargin));
    shape = 0;
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
            error('ricemath:dimensional:invalid_input', 'Expected full real numeric inputs');
        end
        try
            shape = bsxfun(@plus, shape, zeros(size(value)));
        catch fault
            error('ricemath:dimensional:invalid_input', '%s', fault.message);
        end
    end
    for index = 1:numel(varargin)
        value = bsxfun(@plus, varargin{index}, zeros(size(shape)));
        if use_single
            varargin{index} = single(value);
        else
            varargin{index} = double(value);
        end
    end
    if use_single
        name = [name '_f32'];
    end
    out = ricemath_dimensional_mex(name, varargin{:});
end
